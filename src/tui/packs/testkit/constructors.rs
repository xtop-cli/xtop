//! Sample snapshot-data constructors.

use xtop_addon_api::model::{CpuInfo, NetworkInfo, SystemInfo, SystemSnapshot};

pub fn cpu(id: usize, usage: f64, frequency: u64) -> CpuInfo {
    CpuInfo {
        name: format!("cpu{id}"),
        usage,
        cpu_id: id,
        frequency,
        governor: "powersave".into(),
        temp_c: None,
    }
}

pub fn network(name: &str, rx: u64, tx: u64, rx_speed: f64, tx_speed: f64) -> NetworkInfo {
    NetworkInfo {
        name: name.into(),
        received: rx,
        transmitted: tx,
        rx_speed,
        tx_speed,
        ip: vec!["10.0.0.2".into()],
        ..NetworkInfo::default()
    }
}

/// A neutral snapshot: nothing populated except a small `sys_info`
/// hostname so header has text to draw; every metric zeroed or empty.
pub fn neutral_snapshot() -> SystemSnapshot {
    SystemSnapshot {
        cpus: Vec::new(),
        memory: xtop_addon_api::model::MemoryInfo {
            total: 0,
            used: 0,
            available: 0,
            free: 0,
            percent: 0.0,
        },
        swap: xtop_addon_api::model::SwapInfo {
            total: 0,
            used: 0,
            free: 0,
            percent: 0.0,
        },
        disks: Vec::new(),
        networks: Vec::new(),
        processes: Vec::new(),
        load_avg: xtop_addon_api::model::LoadAvg {
            one: 0.0,
            five: 0.0,
            fifteen: 0.0,
        },
        uptime: 0,
        cpu_temp: 0.0,
        disk_io: Vec::new(),
        batteries: Vec::new(),
        gpus: Vec::new(),
        sys_info: SystemInfo {
            hostname: "testhost".into(),
            os_version: String::new(),
            kernel: String::new(),
            desktop_env: String::new(),
            shell: String::new(),
            cpu_model: None,
            package_power_w: None,
        },
        ..SystemSnapshot::default()
    }
}
