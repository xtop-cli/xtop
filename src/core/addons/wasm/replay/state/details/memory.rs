use xtop_addon_api::model::{MemoryDetails, PressureSample};
use xtop_addon_api::widget as c;

pub(super) fn memory_to_contract(memory: &MemoryDetails) -> c::MemoryDetails {
    c::MemoryDetails {
        buffers: memory.buffers,
        cached: memory.cached,
        shared: memory.shared,
        slab_reclaimable: memory.slab_reclaimable,
        cpu_pressure: memory.cpu_pressure.as_ref().map(pressure_to_contract),
        memory_pressure: memory.memory_pressure.as_ref().map(pressure_to_contract),
        io_pressure: memory.io_pressure.as_ref().map(pressure_to_contract),
        zram: memory
            .zram
            .iter()
            .map(|zram| c::ZramInfo {
                name: zram.name.clone(),
                disk_size: zram.disk_size,
                orig_data_size: zram.orig_data_size,
                compr_data_size: zram.compr_data_size,
                mem_used: zram.mem_used,
                algorithm: zram.algorithm.clone(),
            })
            .collect(),
        numa_nodes: memory.numa_nodes,
    }
}

pub(super) fn pressure_to_contract(pressure: &PressureSample) -> c::PressureSample {
    c::PressureSample {
        avg10: pressure.avg10,
        avg60: pressure.avg60,
        avg300: pressure.avg300,
    }
}
