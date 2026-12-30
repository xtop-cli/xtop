use std::path::PathBuf;
use std::process::{Child, ChildStdin};
use std::sync::mpsc::Receiver;

#[derive(Debug)]
pub(crate) struct ProcessHost {
    pub(super) entrypoint: PathBuf,
    pub(super) child: Option<Child>,
    pub(super) stdin: Option<ChildStdin>,
    pub(super) lines: Option<Receiver<String>>,
    pub(super) next_id: u64,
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

    pub(super) fn stop(&mut self) {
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
