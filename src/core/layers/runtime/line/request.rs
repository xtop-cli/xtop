use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

use super::LineProcess;

impl LineProcess {
    /// Send one JSON request line and wait up to `timeout` for one response.
    pub(crate) fn request(
        &mut self,
        value: &serde_json::Value,
        timeout: Duration,
    ) -> Result<serde_json::Value, String> {
        if !self.is_alive() {
            self.mark_dead();
            return Err("process is not running".to_string());
        }
        let mut line = serde_json::to_vec(value).map_err(|error| error.to_string())?;
        line.push(b'\n');
        let Some(stdin) = self.stdin.as_mut() else {
            self.mark_dead();
            return Err("process stdin is closed".to_string());
        };
        if let Err(error) = stdin.write_all(&line).and_then(|_| stdin.flush()) {
            self.mark_dead();
            return Err(format!("failed to write request: {error}"));
        }
        match self.rx.recv_timeout(timeout) {
            Ok(Ok(bytes)) => match serde_json::from_slice::<serde_json::Value>(&bytes) {
                Ok(value) => Ok(value),
                Err(error) => {
                    self.mark_dead();
                    Err(format!("invalid JSON response: {error}"))
                }
            },
            Ok(Err(error)) => {
                self.mark_dead();
                Err(error)
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                self.mark_dead();
                Err(format!("timed out after {} ms", timeout.as_millis()))
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                self.mark_dead();
                Err("process exited".to_string())
            }
        }
    }

    fn mark_dead(&mut self) {
        if self.dead {
            return;
        }
        self.dead = true;
        self.stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for LineProcess {
    fn drop(&mut self) {
        self.mark_dead();
    }
}
