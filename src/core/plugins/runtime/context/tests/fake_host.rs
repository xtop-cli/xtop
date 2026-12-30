use crate::core::plugins::runtime::host::{AlertThresholds, HostState, RuntimeConfig};
use xtop_addon_api::model::{
    LoadAvg, MemoryInfo, ProcessInfo, SwapInfo, SystemInfo, SystemSnapshot,
};

/// Minimal host double: serves back the snapshot it was built with.
pub(super) struct FakeHost {
    snapshot: SystemSnapshot,
}

impl FakeHost {
    pub(super) fn new(processes: Vec<ProcessInfo>) -> Self {
        Self {
            snapshot: SystemSnapshot {
                cpus: vec![],
                memory: MemoryInfo {
                    total: 0,
                    used: 0,
                    available: 0,
                    free: 0,
                    percent: 0.0,
                },
                swap: SwapInfo {
                    total: 0,
                    used: 0,
                    free: 0,
                    percent: 0.0,
                },
                disks: vec![],
                networks: vec![],
                processes,
                load_avg: LoadAvg {
                    one: 0.0,
                    five: 0.0,
                    fifteen: 0.0,
                },
                uptime: 0,
                cpu_temp: 0.0,
                disk_io: vec![],
                batteries: vec![],
                gpus: vec![],
                sys_info: SystemInfo::default(),
                ..SystemSnapshot::default()
            },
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
            cpu_high: 0.0,
            mem_high: 0.0,
            disk_high: 0.0,
        }
    }

    fn config(&self) -> RuntimeConfig {
        RuntimeConfig {
            theme: String::new(),
            layout: String::new(),
            interval_ms: 0,
            hostname: String::new(),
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
