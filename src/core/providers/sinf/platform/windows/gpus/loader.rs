//! Background sinf GPU loader thread.

use std::sync::mpsc::{channel, Receiver, TryRecvError};

use sinf::gpu::Gpus;

/// Start the background sinf GPU load; `None` when the thread cannot spawn.
pub(super) fn spawn_loader(detailed: bool) -> Option<Receiver<Result<Gpus, sinf::Error>>> {
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("xtop-gpus".into())
        .spawn(move || {
            let loaded = if detailed {
                Gpus::new_with_refreshed_list()
            } else {
                Gpus::new_with_refreshed_names()
            };
            let _ = tx.send(loaded);
        })
        .ok()?;
    Some(rx)
}

/// Non-blocking poll of the loader channel.
pub(super) fn poll(rx: &Receiver<Result<Gpus, sinf::Error>>) -> Option<Result<Gpus, sinf::Error>> {
    match rx.try_recv() {
        Ok(loaded) => Some(loaded),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(Err(sinf::Error::Unsupported)),
    }
}
