use xtop_addon_api::model::{LoadAvg, SystemInfo, SystemSnapshot};

mod devices;
mod processes;
mod resources;

pub(super) fn build_snapshot() -> SystemSnapshot {
    let mut snap = SystemSnapshot {
        cpus: resources::cpus(),
        memory: resources::memory(),
        swap: resources::swap(),
        networks: devices::networks(),
        disks: devices::disks(),
        processes: processes::processes(),
        load_avg: LoadAvg {
            one: 0.42,
            five: 0.50,
            fifteen: 0.60,
        },
        uptime: 90_000,
        sys_info: SystemInfo {
            hostname: "testhost".into(),
            os_version: "TestOS 1.0".into(),
            kernel: "6.1.0-test".into(),
            ..SystemInfo::default()
        },
        ..SystemSnapshot::default()
    };
    snap.cpu_temp = 60.0;
    snap
}
