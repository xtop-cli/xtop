use crate::core::addons::contract::widget::{
    Alerts, Cpu, Details, Load, Memory, RuntimeConfig, SinfInfo, Snapshot, State, Swap,
};

mod details;
mod snapshot;

/// Small populated state shared by the wire tests.
pub fn sample_state() -> State {
    State {
        tick: 7,
        unix_time: 1_700_000_000,
        width: 40,
        height: 12,
        config: RuntimeConfig {
            theme: "tokio".into(),
            layout: "WASM Demo".into(),
            interval_ms: 1000,
            hostname: "box".into(),
        },
        alerts: Alerts {
            cpu_high: 90.0,
            mem_high: 90.0,
            disk_high: 90.0,
        },
        snapshot: Snapshot {
            cpus: vec![Cpu {
                name: "cpu0".into(),
                usage: 42.0,
                cpu_id: 0,
                frequency: 3600,
                governor: "schedutil".into(),
                temp_c: Some(55.0),
            }],
            memory: Memory {
                total: 100,
                used: 50,
                available: 50,
                free: 50,
                percent: 50.0,
            },
            swap: Swap {
                total: 0,
                used: 0,
                free: 0,
                percent: 0.0,
            },
            disks: vec![],
            networks: vec![],
            processes: vec![],
            load: Load {
                one: 0.5,
                five: 0.4,
                fifteen: 0.3,
            },
            uptime: 123,
            cpu_temp: 55.0,
            disk_io: vec![],
            batteries: vec![],
            gpus: vec![],
            sys: SinfInfo::default(),
            details: Details::default(),
        },
    }
}

/// Fully populated state matching the v1 wire fixture.
pub fn golden_state() -> State {
    State {
        tick: 42,
        unix_time: 1_700_000_000,
        width: 80,
        height: 24,
        config: RuntimeConfig {
            theme: "tokio".to_string(),
            layout: "main".to_string(),
            interval_ms: 1000,
            hostname: "fixture-host".to_string(),
        },
        alerts: Alerts {
            cpu_high: 90.0,
            mem_high: 85.0,
            disk_high: 80.0,
        },
        snapshot: snapshot::snapshot(),
    }
}
