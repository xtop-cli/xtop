use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use super::ProcessHost;

impl ProcessHost {
    pub(crate) fn start(&mut self) -> Result<(), String> {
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
}
