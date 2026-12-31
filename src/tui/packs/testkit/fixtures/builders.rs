//! State builder methods on `TinyState`.

use std::collections::VecDeque;

use serde_json::Value;

use xtop_addon_api::model::ProcessInfo;

use super::state::TinyState;

impl TinyState {
    pub fn set_processes(&mut self, list: Vec<ProcessInfo>) {
        self.snap.processes = list.clone();
        self.processes = list;
    }

    pub fn with_options(mut self, value: Value) -> Self {
        self.options = Some(value);
        self
    }

    /// Fill the load-average history with a sine-ish series in
    /// `0.0..=3.0` (24 samples) — drives the summary/sensors charts.
    pub fn with_load_history(mut self) -> Self {
        let mut h = VecDeque::new();
        for t in 0..24 {
            let v = 1.5 + (t as f64 / 4.0).sin() * 1.5;
            h.push_back((t as f64, v.max(0.0)));
        }
        self.load_history = h;
        self
    }

    /// Fill the aggregate disk read/write histories with ramps in B/s
    /// (24 samples) — drives the disk_io dual chart.
    #[allow(dead_code)]
    pub fn with_disk_history(mut self) -> Self {
        let mut r = VecDeque::new();
        let mut w = VecDeque::new();
        for t in 0..24 {
            r.push_back((t as f64, 1024.0 * (10.0 + 4.0 * t as f64)));
            w.push_back((t as f64, 1024.0 * (5.0 + 2.0 * t as f64)));
        }
        self.disk_read_history = r;
        self.disk_write_history = w;
        self
    }

    /// Fill the RAM used-percent history with `series` (0..=100 values).
    pub fn set_mem_history(&mut self, series: &[f64]) {
        self.mem_history = series
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, v))
            .collect();
    }

    pub fn with_cores(mut self, cores: usize) -> Self {
        self.logical_cores = cores;
        self
    }

    pub fn with_query(mut self, q: &str) -> Self {
        self.query = q.to_string();
        self.searching = !q.is_empty();
        self
    }

    pub fn with_sort_desc(mut self, desc: bool) -> Self {
        self.sort_desc = desc;
        self
    }

    pub fn with_selected(mut self, pid: u32) -> Self {
        self.selected_pid = Some(pid);
        self
    }
}
