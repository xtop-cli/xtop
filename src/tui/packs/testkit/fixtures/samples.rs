//! Sampled `TinyState` constructors with snapshot data and histories.

use std::collections::VecDeque;

use xtop_addon_api::model::{BatteryInfo, CpuInfo, LoadAvg, MemoryInfo, SwapInfo};

use super::super::{cpu, network, process};
use super::state::TinyState;

impl TinyState {
    /// A sampled state with per-core temperatures (`temp_c`) set from a
    /// fabricated ramp (cool cores first) plus `n` matching histories.
    pub fn sampled_temps(n: usize) -> Self {
        let mut state = Self::empty();
        let cpus: Vec<CpuInfo> = (0..n)
            .map(|i| {
                let mut c = cpu(i, (10 + i * 8) as f64 % 95.0, 2_400 + i as u64 * 200);
                c.temp_c = Some(35.0 + i as f32 * 2.5);
                c
            })
            .collect();
        state.set_cpus(cpus);
        state.snap.load_avg = LoadAvg {
            one: 2.5,
            five: 2.1,
            fifteen: 1.8,
        };
        state
    }

    pub fn sampled() -> Self {
        let mut state = Self::empty();
        state.set_cpus(vec![cpu(0, 42.5, 3_000), cpu(1, 73.0, 3_500)]);
        state.snap.memory = MemoryInfo {
            total: 16 * 1024 * 1024 * 1024,
            used: 8 * 1024 * 1024 * 1024,
            available: 8 * 1024 * 1024 * 1024,
            free: 7 * 1024 * 1024 * 1024,
            percent: 50.0,
        };
        state.snap.swap = SwapInfo {
            total: 2 * 1024 * 1024 * 1024,
            used: 256 * 1024 * 1024,
            free: 1024 * 1024 * 1024,
            percent: 12.5,
        };
        state
            .snap
            .networks
            .push(network("eth0", 1024 * 1024, 512 * 1024, 30.0, 15.0));
        state.snap.batteries.push(BatteryInfo {
            name: "BAT0".into(),
            percentage: 80.0,
            state: "Discharging".into(),
            time_to_full: None,
            time_to_empty: Some(3600),
            health: 95.0,
            cycle_count: Some(120),
        });
        let mut cpu_hist_a = VecDeque::new();
        let mut cpu_hist_b = VecDeque::new();
        for (i, v) in [(0.0, 10.0), (1.0, 20.0), (2.0, 30.0), (3.0, 42.5)] {
            cpu_hist_a.push_back((i, v));
            cpu_hist_b.push_back((i, v - 5.0));
        }
        let mut mem_hist = VecDeque::new();
        for (i, v) in [(0.0, 10.0), (1.0, 25.0), (2.0, 40.0)] {
            mem_hist.push_back((i, v));
        }
        let mut net_hist = VecDeque::new();
        for (i, v) in [(0.0, 5.0), (1.0, 20.0), (2.0, 50.0)] {
            net_hist.push_back((i, v));
        }
        state.cpu_history = vec![cpu_hist_a, cpu_hist_b];
        state.mem_history = mem_hist;
        state.net_rx_history = net_hist.clone();
        state.net_tx_history = net_hist;
        state.set_processes(vec![process(1, 12.5)]);
        state
    }
}
