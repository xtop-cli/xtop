//! Shared sampling and rendering for the headless monitoring commands.

use std::time::{Duration, Instant};

use crate::core::plugins::runtime::SystemDataProvider;
use crate::core::providers::sinf::SinfProvider;
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

mod format;
mod processes_json;
mod report;
mod status_json;

pub(crate) use format::print_processes;
pub(crate) use processes_json::processes_value;
pub(crate) use report::average_cpu;
pub(crate) use status_json::status_value;

/// Warm-up window covering sinf's 200 ms minimum CPU update interval. The
/// wait is shortened by provider construction time, so one-shot commands do
/// not add a full fixed delay on top of startup.
const SAMPLE_WARMUP_MS: u64 = 230;

/// A live provider that has already taken the sample CPU and rate metrics
/// need. Reuse it for watch mode so deltas are measured between refreshes.
pub(crate) struct Monitor {
    provider: SinfProvider,
}

impl Monitor {
    pub(crate) fn try_new() -> anyhow::Result<Self> {
        let started = Instant::now();
        let mut provider = SinfProvider::try_new()
            .map_err(|error| anyhow::anyhow!("failed to initialize sinf: {error}"))?;
        let settle = Duration::from_millis(SAMPLE_WARMUP_MS).saturating_sub(started.elapsed());
        if !settle.is_zero() {
            std::thread::sleep(settle);
        }
        provider.refresh_all();
        Ok(Self { provider })
    }

    /// Wait for deferred GPU data (Windows background load; no-op elsewhere).
    pub(crate) fn wait_for_gpus(&mut self) {
        self.provider.ensure_gpus_ready();
    }

    pub(crate) fn snapshot(&self) -> (SystemSnapshot, SystemInfo) {
        (self.provider.snapshot(), self.provider.system_info())
    }

    pub(crate) fn refresh(&mut self) {
        self.provider.refresh_all();
    }
}

/// One-shot sample for status snapshots (waits for deferred GPUs).
pub(crate) fn sample() -> anyhow::Result<(SystemSnapshot, SystemInfo)> {
    let mut monitor = Monitor::try_new()?;
    monitor.wait_for_gpus();
    Ok(monitor.snapshot())
}

/// One-shot sample for the process list (does not need GPUs).
pub(crate) fn sample_processes() -> anyhow::Result<(SystemSnapshot, SystemInfo)> {
    Ok(Monitor::try_new()?.snapshot())
}
