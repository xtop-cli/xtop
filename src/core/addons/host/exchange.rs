use std::io::Write;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use serde_json::Value;

use xtop_addon_api::{ProcessRequest, ProcessResponse};

use super::ProcessHost;

impl ProcessHost {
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
}
