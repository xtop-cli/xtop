//! CPU sample constructors and history setters on `TinyState`.

use std::collections::VecDeque;

use xtop_addon_api::model::CpuInfo;

use super::super::{cpu, process};
use super::state::TinyState;

impl TinyState {
    /// A sampled state with `n` cores (ids 0..n, distinct usages and
    /// frequencies) plus one matching history per core.
    pub fn sampled_cpus(n: usize) -> Self {
        let mut state = Self::empty();
        let cpus: Vec<CpuInfo> = (0..n)
            .map(|i| cpu(i, (10 + i * 8) as f64 % 95.0, 2_400 + i as u64 * 200))
            .collect();
        state.set_cpus(cpus);
        let histories: Vec<VecDeque<(f64, f64)>> = (0..n)
            .map(|i| {
                let mut h = VecDeque::new();
                for t in 0..6 {
                    h.push_back((t as f64, (20.0 + i as f64 * 5.0 + t as f64 * 8.0) % 95.0));
                }
                h
            })
            .collect();
        state.cpu_history = histories;
        state.set_processes(vec![process(1, 12.5)]);
        state
    }

    pub fn set_cpus(&mut self, cpus: Vec<CpuInfo>) {
        self.snap.cpus = cpus;
        self.cpu_history = self
            .snap
            .cpus
            .iter()
            .map(|c| {
                let mut h = VecDeque::new();
                for t in 0..6 {
                    h.push_back((
                        t as f64,
                        c.usage.fract() * 0.0 + (t as f64 * 7.0) % 90.0 + c.cpu_id as f64,
                    ));
                }
                h
            })
            .collect();
    }
}
