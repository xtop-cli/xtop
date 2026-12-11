//! Shared sampling and rendering for the headless monitoring commands.

use std::time::Duration;

use crate::core::plugin_contract::model::{SystemInfo, SystemSnapshot};
use crate::core::plugin_contract::SystemDataProvider;
use crate::core::providers::sinf::SinfProvider;

mod format;
mod processes_json;
mod report;
mod status_json;

pub(crate) use format::print_processes;
pub(crate) use processes_json::processes_value;
pub(crate) use report::average_cpu;
pub(crate) use status_json::status_value;

const SAMPLE_SETTLE_MS: u64 = 200;

/// A live provider that has already taken the two samples CPU and rate
/// metrics need. Reuse it for watch mode so deltas are measured between
/// successive refreshes.
pub(crate) struct Monitor {
    provider: SinfProvider,
}

impl Monitor {
    pub(crate) fn try_new() -> anyhow::Result<Self> {
        let mut provider = SinfProvider::try_new()
            .map_err(|error| anyhow::anyhow!("failed to initialize sinf: {error}"))?;
        provider.refresh_all();
        std::thread::sleep(Duration::from_millis(SAMPLE_SETTLE_MS));
        provider.refresh_all();
        Ok(Self { provider })
    }

    pub(crate) fn snapshot(&self) -> (SystemSnapshot, SystemInfo) {
        (self.provider.snapshot(), self.provider.system_info())
    }

    pub(crate) fn refresh(&mut self) {
        self.provider.refresh_all();
    }
}

/// One-shot sample for status and processes.
pub(crate) fn sample() -> anyhow::Result<(SystemSnapshot, SystemInfo)> {
    Ok(Monitor::try_new()?.snapshot())
}
