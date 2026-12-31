//! Synchronous GPU source wrapper.
//!
//! `new(detailed)` loads immediately (`new_with_refreshed_list` when detailed,
//! `new_with_refreshed_names` otherwise) and `refresh(detailed)` refreshes
//! only when detailed.

use sinf::gpu::{Gpu, Gpus};

pub struct GpuSource {
    inner: Gpus,
}

impl GpuSource {
    pub fn new(detailed: bool) -> Result<Self, sinf::Error> {
        let inner = if detailed {
            Gpus::new_with_refreshed_list()?
        } else {
            Gpus::new_with_refreshed_names()?
        };
        Ok(Self { inner })
    }

    /// Synchronous load (one-shot commands that need GPUs immediately).
    pub fn load(detailed: bool) -> Result<Self, sinf::Error> {
        Self::new(detailed)
    }

    pub fn refresh(&mut self, detailed: bool) {
        if detailed {
            self.inner.refresh(true);
        }
    }

    pub fn needs_fallback(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Gpu> {
        self.inner.iter()
    }
}
