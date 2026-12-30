//! Fake host state for the widget adapter tests.

use crate::core::plugins::runtime::{AlertThresholds, HostState, RuntimeConfig};
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

pub(super) struct FakeHost {
    snapshot: SystemSnapshot,
}

impl FakeHost {
    pub(super) fn new() -> Self {
        Self {
            snapshot: SystemSnapshot::default(),
        }
    }
}

impl HostState for FakeHost {
    fn snapshot(&self) -> SystemSnapshot {
        self.snapshot.clone()
    }

    fn system_info(&self) -> SystemInfo {
        self.snapshot.sys_info.clone()
    }

    fn kill_process(&mut self, _pid: u32) -> bool {
        false
    }

    fn set_alert_thresholds(&mut self, _cpu: f64, _mem: f64, _disk: f64) {}

    fn alerts(&self) -> AlertThresholds {
        AlertThresholds {
            cpu_high: 90.0,
            mem_high: 90.0,
            disk_high: 90.0,
        }
    }

    fn config(&self) -> RuntimeConfig {
        RuntimeConfig {
            theme: "tokio".into(),
            layout: "Base".into(),
            interval_ms: 1000,
            hostname: "test-box".into(),
        }
    }

    fn set_theme_by_name(&mut self, _name: &str) -> bool {
        false
    }

    fn set_layout_by_name(&mut self, _name: &str) -> bool {
        false
    }

    fn set_update_interval_ms(&mut self, _ms: u64) {}
}
