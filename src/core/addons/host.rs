//! Line-delimited JSON process host for `process_json_v1` addons.
use super::contract::{ProcessRequest, ProcessResponse};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub(crate) struct ProcessHost {
    entrypoint: PathBuf,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    lines: Option<Receiver<String>>,
    next_id: u64,
}

impl ProcessHost {
    pub(crate) fn new(entrypoint: PathBuf) -> Self {
        Self {
            entrypoint,
            child: None,
            stdin: None,
            lines: None,
            next_id: 1,
        }
    }

    pub(crate) fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.request_timeout(method, params, Duration::from_secs(5))
    }

    pub(crate) fn request_timeout(
        &mut self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        if self.child.is_none() {
            self.start()?;
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let line = serde_json::to_string(&ProcessRequest::new(id, method, params))
            .map_err(|error| format!("failed to encode addon request: {error}"))?;
        match self.exchange(id, &line, timeout) {
            Ok(value) => Ok(value),
            Err(error) => {
                self.stop();
                Err(error)
            }
        }
    }
    /// Ask the addon to shut down, then kill it if it is still running.
    pub(crate) fn shutdown(&mut self) {
        if self.child.is_some() {
            let id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
            if let Ok(line) = serde_json::to_string(&ProcessRequest::shutdown(id)) {
                if let Some(stdin) = self.stdin.as_mut() {
                    let _ = stdin.write_all(format!("{line}\n").as_bytes());
                    let _ = stdin.flush();
                }
            }
        }
        self.stop();
    }
    pub(super) fn start(&mut self) -> Result<(), String> {
        self.stop();
        let mut attempts = 0;
        let mut child = loop {
            match Command::new(&self.entrypoint)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
            {
                Ok(child) => break child,
                Err(error)
                    if error.kind() == std::io::ErrorKind::ExecutableFileBusy && attempts < 20 =>
                {
                    attempts += 1;
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => {
                    return Err(format!(
                        "failed to start {}: {error}",
                        self.entrypoint.display()
                    ))
                }
            }
        };
        let stdin = child.stdin.take().ok_or("addon stdin unavailable")?;
        let stdout = child.stdout.take().ok_or("addon stdout unavailable")?;
        let (sender, receiver) = mpsc::channel();
        let file = self.entrypoint.file_name().and_then(|name| name.to_str());
        let name = format!("xtop-addon-{}", file.unwrap_or("process"));
        std::thread::Builder::new()
            .name(name)
            .spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    match line {
                        Ok(line) => {
                            if sender.send(line).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|error| format!("failed to start addon reader: {error}"))?;
        self.child = Some(child);
        self.stdin = Some(stdin);
        self.lines = Some(receiver);
        Ok(())
    }

    fn exchange(&mut self, id: u64, line: &str, timeout: Duration) -> Result<Value, String> {
        let stdin = self.stdin.as_mut().ok_or("addon process is not running")?;
        stdin
            .write_all(line.as_bytes())
            .and_then(|_| stdin.write_all(b"\n"))
            .and_then(|_| stdin.flush())
            .map_err(|error| format!("failed to write addon request: {error}"))?;
        let receiver = self.lines.as_ref().ok_or("addon reader is not running")?;
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err("addon request timed out".to_string());
            }
            match receiver.recv_timeout(remaining) {
                Ok(line) => {
                    let response: ProcessResponse = serde_json::from_str(&line)
                        .map_err(|error| format!("invalid addon response: {error}"))?;
                    if response.id != id {
                        continue;
                    }
                    if let Some(error) = response.error {
                        return Err(error);
                    }
                    return Ok(response.result.unwrap_or(Value::Null));
                }
                Err(RecvTimeoutError::Timeout) => return Err("addon request timed out".into()),
                Err(RecvTimeoutError::Disconnected) => {
                    return Err("addon process closed its output".into())
                }
            }
        }
    }

    fn stop(&mut self) {
        self.stdin.take();
        self.lines.take();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Drop for ProcessHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}
