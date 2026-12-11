//! Memory and swap output.

use crate::cli::format::format_bytes;
use crate::core::plugin_contract::model::SystemSnapshot;

pub(super) fn print_memory(snapshot: &SystemSnapshot) {
    println!(
        "memory: {} / {} ({:.1}%)",
        format_bytes(snapshot.memory.used),
        format_bytes(snapshot.memory.total),
        snapshot.memory.percent
    );
}

pub(super) fn print_memory_section(snapshot: &SystemSnapshot) {
    println!(
        "memory: {} / {} ({:.1}%)  available {}  free {}",
        format_bytes(snapshot.memory.used),
        format_bytes(snapshot.memory.total),
        snapshot.memory.percent,
        format_bytes(snapshot.memory.available),
        format_bytes(snapshot.memory.free)
    );
    if let Some(details) = &snapshot.details.memory {
        println!(
            "  cached {}  buffers {}  shared {}  slab {}",
            format_bytes(details.cached),
            format_bytes(details.buffers),
            format_bytes(details.shared),
            format_bytes(details.slab_reclaimable)
        );
        if let Some(pressure) = details.memory_pressure {
            println!(
                "  pressure: cpu {:.2}%  memory {:.2}%  io {:.2}% (avg10)",
                details.cpu_pressure.map_or(0.0, |value| value.avg10),
                pressure.avg10,
                details.io_pressure.map_or(0.0, |value| value.avg10),
            );
        }
        for zram in &details.zram {
            println!(
                "  zram {}: {} -> {} ({} in memory)",
                zram.name,
                format_bytes(zram.orig_data_size),
                format_bytes(zram.compr_data_size),
                format_bytes(zram.mem_used)
            );
        }
    }
}

pub(super) fn print_swap(snapshot: &SystemSnapshot) {
    println!(
        "swap: {} / {} ({:.1}%)",
        format_bytes(snapshot.swap.used),
        format_bytes(snapshot.swap.total),
        snapshot.swap.percent
    );
}
