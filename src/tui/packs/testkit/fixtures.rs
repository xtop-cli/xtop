//! The `WidgetState` test double and its sample-data constructors.

use std::collections::{HashMap, VecDeque};

use crate::core::plugin_contract::model::{
    BatteryInfo, CpuInfo, LoadAvg, MemoryInfo, ProcessInfo, SwapInfo, SystemSnapshot,
};
use crate::core::plugin_contract::AlertThresholds;
use serde_json::Value;

use super::{cpu, neutral_snapshot, process};

/// The process rows the double returns from `process_view()` (search
/// filtering and sorting are kernel-side; the double returns what the test
/// set).
pub struct TinyState {
    pub snap: SystemSnapshot,
    pub fg: [u8; 3],
    pub bg: [u8; 3],
    pub palette: [[u8; 3]; 16],
    pub alerts: AlertThresholds,
    pub processes: Vec<ProcessInfo>,
    pub cpu_history: Vec<VecDeque<(f64, f64)>>,
    pub mem_history: VecDeque<(f64, f64)>,
    pub net_rx_history: VecDeque<(f64, f64)>,
    pub net_tx_history: VecDeque<(f64, f64)>,
    pub disk_read_history: VecDeque<(f64, f64)>,
    pub disk_write_history: VecDeque<(f64, f64)>,
    pub load_history: VecDeque<(f64, f64)>,
    pub options: Option<Value>,
    pub logical_cores: usize,
    pub query: String,
    pub searching: bool,
    pub selected_pid: Option<u32>,
    pub sort_label: String,
    pub sort_desc: bool,
    pub uid_map: HashMap<u32, String>,
    pub proc_cpu: HashMap<u32, Vec<f64>>,
}

/// Per-slot distinct RGB so style spot checks can tell roles apart
/// (`[i*16; 3]` per slot, slot 0 = black, slot 15 = white-ish).
pub fn test_palette() -> [[u8; 3]; 16] {
    let mut palette = [[120u8; 3]; 16];
    for (i, entry) in palette.iter_mut().enumerate() {
        *entry = [i as u8 * 16, i as u8 * 16, i as u8 * 16];
    }
    palette
}

impl TinyState {
    pub fn empty() -> Self {
        Self {
            snap: neutral_snapshot(),
            fg: [230; 3],
            bg: [0, 0, 0],
            palette: test_palette(),
            alerts: AlertThresholds {
                cpu_high: 90.0,
                mem_high: 85.0,
                disk_high: 85.0,
            },
            processes: Vec::new(),
            cpu_history: Vec::new(),
            mem_history: VecDeque::new(),
            net_rx_history: VecDeque::new(),
            net_tx_history: VecDeque::new(),
            disk_read_history: VecDeque::new(),
            disk_write_history: VecDeque::new(),
            load_history: VecDeque::new(),
            options: None,
            logical_cores: 8,
            query: String::new(),
            searching: false,
            selected_pid: None,
            sort_label: "CPU%".to_string(),
            sort_desc: true,
            uid_map: HashMap::new(),
            proc_cpu: HashMap::new(),
        }
    }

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
            .push(super::network("eth0", 1024 * 1024, 512 * 1024, 30.0, 15.0));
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

    /// Register a uid→login-name mapping for `uid_to_name`.
    pub fn with_uid(mut self, uid: u32, name: &str) -> Self {
        self.uid_map.insert(uid, name.to_string());
        self
    }

    /// Register a per-process cpu history (oldest → newest, percent of one
    /// logical core) for `process_cpu_history`.
    pub fn with_proc_cpu(mut self, pid: u32, series: &[f64]) -> Self {
        self.proc_cpu.insert(pid, series.to_vec());
        self
    }

    /// Set the snapshot's CPU model (title/spec-line data).
    pub fn set_cpu_model(&mut self, model: Option<&str>) {
        self.snap.sys_info.cpu_model = model.map(str::to_string);
    }

    /// Set the snapshot's package power in watts (`None` hides power UI).
    pub fn set_package_power(&mut self, watts: Option<f64>) {
        self.snap.sys_info.package_power_w = watts;
    }
}
