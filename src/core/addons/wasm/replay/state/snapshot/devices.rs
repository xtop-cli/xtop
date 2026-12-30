use xtop_addon_api::model::{BatteryInfo, GpuInfo};
use xtop_addon_api::widget as c;

pub(super) fn batteries_to_contract(batteries: &[BatteryInfo]) -> Vec<c::Battery> {
    batteries
        .iter()
        .map(|b| c::Battery {
            name: b.name.clone(),
            percentage: b.percentage,
            state: b.state.clone(),
            time_to_full: b.time_to_full,
            time_to_empty: b.time_to_empty,
            health: b.health,
            cycle_count: b.cycle_count,
        })
        .collect()
}

pub(super) fn gpus_to_contract(gpus: &[GpuInfo]) -> Vec<c::Gpu> {
    gpus.iter()
        .map(|gpu| c::Gpu {
            name: gpu.name.clone(),
            usage: gpu.usage,
            temperature: gpu.temperature,
            memory_total: gpu.memory_total,
            memory_used: gpu.memory_used,
        })
        .collect()
}
