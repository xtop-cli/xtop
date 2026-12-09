use sinf::system::{MemoryDetails, MemoryPressure, NumaNode, Pressure, ZramDevice};

use super::super::memory::map_memory;

fn empty_memory() -> MemoryDetails {
    MemoryDetails {
        total: 0,
        free: 0,
        available: 0,
        used: 0,
        buffers: 0,
        cached: 0,
        shared: 0,
        slab_reclaimable: 0,
        swap_total: 0,
        swap_free: 0,
        swap_used: 0,
        huge_pages: None,
        pressure: MemoryPressure::default(),
        numa_nodes: Vec::new(),
        zram_devices: Vec::new(),
        modules: Vec::new(),
    }
}

#[test]
fn empty_extended_memory_is_not_published() {
    assert!(map_memory(&empty_memory()).is_none());
}

#[test]
fn any_extended_memory_field_is_meaningful() {
    let mutators: [fn(&mut MemoryDetails); 9] = [
        |memory| memory.buffers = 1,
        |memory| memory.cached = 1,
        |memory| memory.shared = 1,
        |memory| memory.slab_reclaimable = 1,
        |memory| memory.pressure.cpu = Some(Pressure::default()),
        |memory| memory.pressure.memory = Some(Pressure::default()),
        |memory| memory.pressure.io = Some(Pressure::default()),
        |memory| {
            memory.zram_devices.push(ZramDevice {
                name: "zram0".to_string(),
                disksize: 0,
                orig_data_size: 0,
                compr_data_size: 0,
                mem_used_total: 0,
                algorithm: None,
            });
        },
        |memory| {
            memory.numa_nodes.push(NumaNode {
                id: 0,
                total: 0,
                free: 0,
                used: 0,
                cpus: Vec::new(),
            });
        },
    ];
    for mutate in mutators {
        let mut memory = empty_memory();
        mutate(&mut memory);
        assert!(map_memory(&memory).is_some());
    }
}

#[test]
fn mapped_memory_keeps_reported_values() {
    let mut memory = empty_memory();
    memory.buffers = 10;
    memory.cached = 20;
    let details = map_memory(&memory).expect("meaningful memory");
    assert_eq!(details.buffers, 10);
    assert_eq!(details.cached, 20);
    assert_eq!(details.numa_nodes, 0);
}
