//! Non-Windows CPU usage placeholder: sinf supplies CPU usage there.

use sinf::system::CpuRefreshKind;

/// sinf refreshes CPU usage and frequencies on non-Windows platforms.
pub fn cpu_refresh_kind() -> CpuRefreshKind {
    CpuRefreshKind::everything()
}

/// No-op sampler: `sample()` returns an empty list so the provider keeps
/// reading sinf's CPU usage (historical behavior).
#[derive(Default)]
pub struct CpuUsage;

impl CpuUsage {
    pub fn new() -> Self {
        Self
    }

    pub fn sample(&self) -> Vec<f64> {
        Vec::new()
    }
}
