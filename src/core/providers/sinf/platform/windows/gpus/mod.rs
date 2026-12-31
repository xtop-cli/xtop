//! Deferred Windows GPU source.
//!
//! sinf's Windows GPU list creates a PDH GPU-engine query whose first counter
//! add costs ~650 ms. Windows loads it on a background thread so the TUI
//! first frame does not wait for PDH; one-shot commands call `ensure_ready`
//! before taking a snapshot. Once loaded, behavior matches the synchronous
//! source: the list refreshes every tick when detailed.

mod loader;

use std::sync::mpsc::Receiver;

use sinf::gpu::{Gpu, Gpus};

use loader::{poll, spawn_loader};

enum State {
    Loading(Receiver<Result<Gpus, sinf::Error>>),
    Ready(Gpus),
    Empty,
}

pub struct GpuSource {
    state: State,
}

impl GpuSource {
    /// Provider constructor: load on a background thread (synchronous load
    /// fallback if the thread cannot be spawned).
    pub fn new(detailed: bool) -> Result<Self, sinf::Error> {
        match spawn_loader(detailed) {
            Some(rx) => Ok(Self {
                state: State::Loading(rx),
            }),
            None => Self::load(detailed),
        }
    }

    /// Synchronous load (one-shot commands that need GPUs immediately).
    pub fn load(detailed: bool) -> Result<Self, sinf::Error> {
        let gpus = if detailed {
            Gpus::new_with_refreshed_list()?
        } else {
            Gpus::new_with_refreshed_names()?
        };
        Ok(Self {
            state: State::Ready(gpus),
        })
    }

    /// Adopt the background load if it finished, then refresh when detailed.
    pub fn refresh(&mut self, detailed: bool) {
        let received = match &self.state {
            State::Loading(rx) => poll(rx),
            _ => return,
        };
        if let Some(loaded) = received {
            self.state = match loaded {
                Ok(gpus) => State::Ready(gpus),
                Err(_) => State::Empty,
            };
            return;
        }
        if detailed {
            if let State::Ready(gpus) = &mut self.state {
                gpus.refresh(true);
            }
        }
    }

    /// Block until the background load finishes (one-shot snapshots).
    pub fn ensure_ready(&mut self) {
        if let State::Loading(rx) = &self.state {
            let loaded = rx.recv().ok().and_then(Result::ok);
            self.state = match loaded {
                Some(gpus) => State::Ready(gpus),
                None => State::Empty,
            };
        }
    }

    /// True only when a finished sinf list is empty, so the native fallback
    /// never runs while the background load is still pending.
    pub fn needs_fallback(&self) -> bool {
        matches!(&self.state, State::Ready(gpus) if gpus.is_empty())
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Gpu> {
        match &self.state {
            State::Ready(gpus) => gpus.iter(),
            State::Loading(_) | State::Empty => [].iter(),
        }
    }
}
