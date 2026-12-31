use xtop_addon_api::model::{
    CpuInfo, DiskIOInfo, DiskInfo, LoadAvg, MemoryInfo, NetworkInfo, ProcessInfo, SwapInfo,
    SystemInfo, SystemSnapshot,
};

/// A `SystemSnapshot` carrying exactly the given processes.
pub(crate) fn snapshot_with(processes: Vec<ProcessInfo>) -> SystemSnapshot {
    SystemSnapshot {
        cpus: vec![CpuInfo {
            name: "cpu0".into(),
            usage: 0.0,
            cpu_id: 0,
            frequency: 0,
            governor: String::new(),
            temp_c: None,
        }],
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
        disks: vec![DiskInfo {
            mount_point: "/".into(),
            total_space: 0,
            available_space: 0,
            used_space: 0,
            percent: 0.0,
            file_system: String::new(),
            mount_options: String::new(),
        }],
        networks: vec![NetworkInfo {
            name: "lo".into(),
            received: 0,
            transmitted: 0,
            rx_speed: 0.0,
            tx_speed: 0.0,
            ip: Vec::new(),
            ..NetworkInfo::default()
        }],
        processes,
        load_avg: LoadAvg {
            one: 0.0,
            five: 0.0,
            fifteen: 0.0,
        },
        uptime: 0,
        cpu_temp: 0.0,
        disk_io: vec![DiskIOInfo {
            name: "sda".into(),
            read_bytes: 0,
            write_bytes: 0,
            read_speed: 0.0,
            write_speed: 0.0,
        }],
        batteries: Vec::new(),
        gpus: Vec::new(),
        sys_info: SystemInfo::default(),
        ..SystemSnapshot::default()
    }
}
