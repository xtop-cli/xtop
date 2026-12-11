//! External `xtop-wasm-host` process transport.
//!
//! The kernel spawns one helper process per widget module and speaks the
//! line-delimited JSON protocol defined in [`contract`](super::contract).
//! The helper owns the wasmi sandbox; the kernel only sees responses on a
//! pipe, so a guest can never reach kernel memory or link wasmi.

use std::env;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::Once;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::contract;

/// Environment variable naming an explicit helper binary.
const HOST_ENV: &str = "XTOP_WASM_HOST";

/// Helper binary name (without the platform executable suffix).
const HOST_NAME: &str = "xtop-wasm-host";

/// Maximum bytes in one response line (manifest or draw list).
const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Maximum bytes in one serialized request (a render state can be large).
const MAX_REQUEST_BYTES: usize = 16 * 1024 * 1024;

/// Time allowed for one request/response exchange.
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);

/// Poll interval while waiting for the helper to exit.
const SHUTDOWN_POLL: Duration = Duration::from_millis(10);

/// A host session the widget adapter can drive.
pub(crate) trait Session: Send {
    /// Ask the helper for its manifest.
    fn manifest(&mut self) -> Result<contract::Manifest, String>;

    /// Ask the helper to render one state.
    fn render(&mut self, state: &contract::State) -> Result<contract::DrawList, String>;

    /// Ask the helper to exit and reclaim the process.
    fn shutdown(&mut self);
}

/// Resolve the helper binary from the environment, the kernel binary
/// directory and `PATH`, in that order.
pub(crate) fn resolve_host() -> Option<PathBuf> {
    resolve_host_from(
        env::var_os(HOST_ENV),
        env::current_exe().ok(),
        env::var_os("PATH"),
    )
}

/// Whether a helper binary can be discovered.
///
/// Missing helpers are reported once; callers can then skip WASM widgets
/// without failing the command or the TUI.
pub(crate) fn host_available() -> bool {
    if resolve_host().is_some() {
        return true;
    }
    warn_missing_host();
    false
}

/// Print the shared "helper missing" diagnostic at most once.
pub(crate) fn warn_missing_host() {
    static WARNED: Once = Once::new();
    WARNED.call_once(|| {
        eprintln!(
            "[xtop] {HOST_NAME} not found (set {HOST_ENV} or install it next to xtop); \
             WASM widgets are disabled"
        );
    });
}

fn resolve_host_from(
    env_host: Option<OsString>,
    current_exe: Option<PathBuf>,
    path_value: Option<OsString>,
) -> Option<PathBuf> {
    if let Some(value) = env_host.filter(|value| !value.is_empty()) {
        let candidate = PathBuf::from(value);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Some(exe) = current_exe {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(host_file_name());
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    if let Some(value) = path_value {
        for dir in env::split_paths(&value) {
            let candidate = dir.join(host_file_name());
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

fn host_file_name() -> String {
    format!("{HOST_NAME}{}", env::consts::EXE_SUFFIX)
}

/// One running helper process.
pub(crate) struct ProcessHost {
    child: Child,
    requests: Option<mpsc::Sender<Vec<u8>>>,
    responses: Receiver<Result<contract::Response, String>>,
    reader: Option<JoinHandle<()>>,
    writer: Option<JoinHandle<()>>,
    finished: bool,
}

impl ProcessHost {
    /// Spawn the discovered helper for `module`.
    pub(crate) fn spawn(module: &Path) -> Result<Self, String> {
        let Some(program) = resolve_host() else {
            warn_missing_host();
            return Err(format!("{HOST_NAME} is not available"));
        };
        Self::spawn_program(&program, module)
    }

    /// Spawn `program <module>` with piped stdio.
    pub(crate) fn spawn_program(program: &Path, module: &Path) -> Result<Self, String> {
        let mut command = Command::new(program);
        command.arg(module);
        Self::spawn_command(command)
    }

    /// Spawn a fully configured command with piped stdin/stdout.
    pub(crate) fn spawn_command(mut command: Command) -> Result<Self, String> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let program = command.get_program().to_string_lossy().into_owned();
        let mut child = command
            .spawn()
            .map_err(|error| format!("failed to start {program}: {error}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| format!("{program} stdin unavailable"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| format!("{program} stdout unavailable"))?;

        let (writer, requests) = spawn_writer(stdin)?;
        let (sender, responses) = mpsc::channel();
        let reader = thread::Builder::new()
            .name("xtop-wasm-host-reader".to_string())
            .spawn(move || read_responses(stdout, sender))
            .map_err(|error| format!("failed to start host reader: {error}"))?;

        Ok(Self {
            child,
            requests: Some(requests),
            responses,
            reader: Some(reader),
            writer: Some(writer),
            finished: false,
        })
    }

    fn request(&mut self, request: &contract::Request) -> Result<contract::Response, String> {
        if self.finished {
            return Err(format!("{HOST_NAME} is not running"));
        }
        let mut line = serde_json::to_vec(request)
            .map_err(|error| format!("request encode error: {error}"))?;
        if line.len() > MAX_REQUEST_BYTES {
            return Err(format!(
                "request is {} bytes (cap is {MAX_REQUEST_BYTES})",
                line.len()
            ));
        }
        line.push(b'\n');

        let sender = self
            .requests
            .as_ref()
            .ok_or_else(|| format!("{HOST_NAME} input is closed"))?;
        sender
            .send(line)
            .map_err(|_| format!("{HOST_NAME} input is closed"))?;
        self.receive()
    }

    fn receive(&mut self) -> Result<contract::Response, String> {
        let deadline = Instant::now() + RESPONSE_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.terminate();
                return Err(format!("{HOST_NAME} timed out"));
            }
            match self.responses.recv_timeout(remaining) {
                Ok(Ok(contract::Response::Log { message })) => {
                    eprintln!("[wasm-host] {message}");
                }
                Ok(Ok(response)) => return Ok(response),
                Ok(Err(error)) => {
                    self.terminate();
                    return Err(error);
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.terminate();
                    return Err(format!("{HOST_NAME} timed out"));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.terminate();
                    return Err(format!("{HOST_NAME} stopped responding"));
                }
            }
        }
    }

    /// Send `shutdown` (when possible), then wait, kill and reap the child.
    pub(crate) fn close(&mut self) {
        if self.finished {
            return;
        }
        self.finished = true;

        if let Ok(mut line) = serde_json::to_vec(&contract::Request::Shutdown) {
            line.push(b'\n');
            if let Some(sender) = self.requests.as_ref() {
                let _ = sender.send(line);
            }
        }
        self.requests.take();

        let deadline = Instant::now() + RESPONSE_TIMEOUT;
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() >= deadline => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    break;
                }
                Ok(None) => thread::sleep(SHUTDOWN_POLL),
                Err(_) => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    break;
                }
            }
        }
        self.join_threads();
    }

    fn terminate(&mut self) {
        if self.finished {
            return;
        }
        self.finished = true;
        self.requests.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.join_threads();
    }

    fn join_threads(&mut self) {
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

impl Session for ProcessHost {
    fn manifest(&mut self) -> Result<contract::Manifest, String> {
        match self.request(&contract::Request::Manifest)? {
            contract::Response::Manifest { manifest } => Ok(manifest),
            other => Err(format!("unexpected manifest response: {other:?}")),
        }
    }

    fn render(&mut self, state: &contract::State) -> Result<contract::DrawList, String> {
        let request = contract::Request::Render {
            state: Box::new(state.clone()),
        };
        match self.request(&request)? {
            contract::Response::Draw { ops } => Ok(contract::DrawList { ops }),
            other => Err(format!("unexpected render response: {other:?}")),
        }
    }

    fn shutdown(&mut self) {
        self.close();
    }
}

impl Drop for ProcessHost {
    fn drop(&mut self) {
        self.close();
    }
}

fn spawn_writer(
    stdin: std::process::ChildStdin,
) -> Result<(JoinHandle<()>, mpsc::Sender<Vec<u8>>), String> {
    let (sender, requests) = mpsc::channel::<Vec<u8>>();
    let writer = thread::Builder::new()
        .name("xtop-wasm-host-writer".to_string())
        .spawn(move || {
            let mut stdin = stdin;
            for line in requests {
                if stdin.write_all(&line).and_then(|()| stdin.flush()).is_err() {
                    return;
                }
            }
        })
        .map_err(|error| format!("failed to start host writer: {error}"))?;
    Ok((writer, sender))
}

fn read_responses(
    stdout: std::process::ChildStdout,
    sender: mpsc::Sender<Result<contract::Response, String>>,
) {
    let mut reader = BufReader::new(stdout);
    loop {
        let line = match read_line_limited(&mut reader, MAX_RESPONSE_BYTES) {
            Ok(Some(line)) => line,
            Ok(None) => {
                let _ = sender.send(Err(format!("{HOST_NAME} closed its output")));
                return;
            }
            Err(error) => {
                let _ = sender.send(Err(error));
                return;
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = serde_json::from_str::<contract::Response>(trimmed)
            .map_err(|error| format!("invalid host response: {error}"));
        let stop = response.is_err();
        if sender.send(response).is_err() {
            return;
        }
        if stop {
            return;
        }
    }
}

fn read_line_limited<R: BufRead>(reader: &mut R, limit: usize) -> Result<Option<String>, String> {
    let mut bytes = Vec::new();
    let mut read_any = false;
    loop {
        let available = reader
            .fill_buf()
            .map_err(|error| format!("host read error: {error}"))?;
        if available.is_empty() {
            break;
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let take = newline.unwrap_or(available.len());
        if bytes.len().saturating_add(take) > limit {
            return Err(format!("host response exceeds the {limit}-byte line cap"));
        }
        bytes.extend_from_slice(&available[..take]);
        let consume = newline.map_or(take, |_| take + 1);
        read_any = true;
        reader.consume(consume);
        if newline.is_some() {
            break;
        }
    }
    if !read_any {
        return Ok(None);
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|error| format!("host response is not UTF-8: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn reads_a_line_within_the_cap() {
        let mut input = Cursor::new(b"{\"type\":\"draw\"}\n".to_vec());
        let line = read_line_limited(&mut input, 64).unwrap().unwrap();
        assert_eq!(line, "{\"type\":\"draw\"}");
        assert!(read_line_limited(&mut input, 64).unwrap().is_none());
    }

    #[test]
    fn rejects_lines_over_the_cap() {
        let mut input = Cursor::new(vec![b'a'; 65]);
        let error = read_line_limited(&mut input, 64).unwrap_err();
        assert!(error.contains("64-byte line cap"));
    }

    #[test]
    fn eof_before_a_newline_returns_the_partial_line() {
        let mut input = Cursor::new(b"partial".to_vec());
        assert_eq!(
            read_line_limited(&mut input, 64).unwrap().unwrap(),
            "partial"
        );
    }

    #[test]
    fn explicit_env_path_wins() {
        let exe = env::current_exe().unwrap();
        let found = resolve_host_from(Some(exe.clone().into_os_string()), None, None);
        assert_eq!(found, Some(exe));
    }

    #[test]
    fn sibling_of_the_current_exe_is_used() {
        let dir = test_dir("sibling");
        std::fs::create_dir_all(&dir).unwrap();
        let host = dir.join(host_file_name());
        std::fs::write(&host, b"host").unwrap();
        let exe = dir.join("xtop");
        assert_eq!(resolve_host_from(None, Some(exe), None), Some(host));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn path_is_searched_after_the_sibling() {
        let dir = test_dir("path");
        std::fs::create_dir_all(&dir).unwrap();
        let host = dir.join(host_file_name());
        std::fs::write(&host, b"host").unwrap();
        let path = env::join_paths([dir.as_os_str()]).unwrap();
        assert_eq!(resolve_host_from(None, None, Some(path)), Some(host));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn test_dir(label: &str) -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0);
        env::temp_dir().join(format!(
            "xtop-wasm-client-{label}-{}-{stamp}",
            std::process::id()
        ))
    }
}
