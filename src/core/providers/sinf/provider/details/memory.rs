use crate::core::plugin_contract::model::{MemoryDetails, ZramInfo};
use sinf::system::MemoryDetails as SinfMemoryDetails;

use super::common::optional_pressure;

/// Only map extended memory when sinf actually reports extended data.
pub(crate) fn map_memory(memory: &SinfMemoryDetails) -> Option<MemoryDetails> {
    has_meaningful_data(memory).then(|| MemoryDetails {
        buffers: memory.buffers,
        cached: memory.cached,
        shared: memory.shared,
        slab_reclaimable: memory.slab_reclaimable,
        cpu_pressure: optional_pressure(memory.pressure.cpu),
        memory_pressure: optional_pressure(memory.pressure.memory),
        io_pressure: optional_pressure(memory.pressure.io),
        zram: memory
            .zram_devices
            .iter()
            .map(|zram| ZramInfo {
                name: zram.name.clone(),
                disk_size: zram.disksize,
                orig_data_size: zram.orig_data_size,
                compr_data_size: zram.compr_data_size,
                mem_used: zram.mem_used_total,
                algorithm: zram.algorithm.clone(),
            })
            .collect(),
        numa_nodes: memory.numa_nodes.len(),
    })
}

fn has_meaningful_data(memory: &SinfMemoryDetails) -> bool {
    memory.buffers > 0
        || memory.cached > 0
        || memory.shared > 0
        || memory.slab_reclaimable > 0
        || memory.pressure.cpu.is_some()
        || memory.pressure.memory.is_some()
        || memory.pressure.io.is_some()
        || !memory.zram_devices.is_empty()
        || !memory.numa_nodes.is_empty()
}
