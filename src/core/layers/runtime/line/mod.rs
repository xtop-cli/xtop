//! JSON-line child process transport with bounded lines and timeouts.

mod read;
mod request;

use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use read::read_line_limited;

/// One persistent child process speaking one JSON object per line.
pub(crate) struct LineProcess {
    pub(super) child: Child,
    pub(super) stdin: Option<ChildStdin>,
    pub(super) rx: Receiver<Result<Vec<u8>, String>>,
    pub(super) dead: bool,
}

impl LineProcess {
    /// Spawn `program` with piped stdin/stdout (stderr inherited).
    pub(crate) fn spawn(
        program: &Path,
        args: &[String],
        cwd: &Path,
        env: &[(String, String)],
        max_line: usize,
    ) -> Result<Self, String> {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        for (key, value) in env {
            command.env(key, value);
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("failed to start {}: {error}", program.display()))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "child stdin is unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "child stdout is unavailable".to_string())?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = std::io::BufReader::new(stdout);
            loop {
                match read_line_limited(&mut reader, max_line) {
                    Ok(Some(line)) => {
                        if tx.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Ok(None) => {
                        let _ = tx.send(Err("process exited".to_string()));
                        break;
                    }
                    Err(error) => {
                        let _ = tx.send(Err(error));
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            stdin: Some(stdin),
            rx,
            dead: false,
        })
    }

    /// Whether the child is known to be alive.
    pub(crate) fn is_alive(&mut self) -> bool {
        if self.dead {
            return false;
        }
        matches!(self.child.try_wait(), Ok(None))
    }
}
