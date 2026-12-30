use xtop_addon_api::model::{DiskInfo, NetworkInfo};

pub(super) fn networks() -> Vec<NetworkInfo> {
    vec![NetworkInfo {
        name: "eth0".into(),
        received: 4096,
        transmitted: 2048,
        rx_speed: 1024.0 * 1024.0,
        tx_speed: 512.0 * 1024.0,
        ip: vec!["192.168.1.10".into()],
        ..NetworkInfo::default()
    }]
}

pub(super) fn disks() -> Vec<DiskInfo> {
    vec![DiskInfo {
        mount_point: "/".into(),
        total_space: 500 * 1024 * 1024 * 1024,
        available_space: 400 * 1024 * 1024 * 1024,
        used_space: 100 * 1024 * 1024 * 1024,
        percent: 20.0,
        file_system: "ext4".into(),
        mount_options: "rw".into(),
    }]
}
