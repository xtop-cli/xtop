use xtop_addon_api::model::{CpuInfo, MemoryInfo, SwapInfo};

pub(super) fn cpus() -> Vec<CpuInfo> {
    (0..4)
        .map(|id| CpuInfo {
            name: format!("cpu{id}"),
            usage: 10.0 + id as f64 * 15.0,
            cpu_id: id,
            frequency: 3_200,
            governor: "schedutil".into(),
            temp_c: Some(40.0 + id as f32 * 5.0),
        })
        .collect()
}

pub(super) fn memory() -> MemoryInfo {
    MemoryInfo {
        total: 16 * 1024 * 1024 * 1024,
        used: 8 * 1024 * 1024 * 1024,
        available: 8 * 1024 * 1024 * 1024,
        free: 4 * 1024 * 1024 * 1024,
        percent: 50.0,
    }
}

pub(super) fn swap() -> SwapInfo {
    SwapInfo {
        total: 4 * 1024 * 1024 * 1024,
        used: 1024 * 1024 * 1024,
        free: 3 * 1024 * 1024 * 1024,
        percent: 25.0,
    }
}
