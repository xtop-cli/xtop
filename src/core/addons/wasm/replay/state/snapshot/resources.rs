use xtop_addon_api::model::{CpuInfo, LoadAvg, MemoryInfo, SwapInfo};
use xtop_addon_api::widget as c;

pub(super) fn cpus_to_contract(cpus: &[CpuInfo]) -> Vec<c::Cpu> {
    cpus.iter()
        .map(|cpu| c::Cpu {
            name: cpu.name.clone(),
            usage: cpu.usage,
            cpu_id: cpu.cpu_id,
            frequency: cpu.frequency,
            governor: cpu.governor.clone(),
            temp_c: cpu.temp_c,
        })
        .collect()
}

pub(super) fn memory_to_contract(memory: &MemoryInfo) -> c::Memory {
    c::Memory {
        total: memory.total,
        used: memory.used,
        available: memory.available,
        free: memory.free,
        percent: memory.percent,
    }
}

pub(super) fn swap_to_contract(swap: &SwapInfo) -> c::Swap {
    c::Swap {
        total: swap.total,
        used: swap.used,
        free: swap.free,
        percent: swap.percent,
    }
}

pub(super) fn load_to_contract(load: &LoadAvg) -> c::Load {
    c::Load {
        one: load.one,
        five: load.five,
        fifteen: load.fifteen,
    }
}
