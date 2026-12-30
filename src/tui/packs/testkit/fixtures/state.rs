//! The `TinyState` test double struct, palette and empty constructor.

use std::collections::{HashMap, VecDeque};

use crate::core::plugins::runtime::AlertThresholds;
use serde_json::Value;
use xtop_addon_api::model::{ProcessInfo, SystemSnapshot};

use super::super::neutral_snapshot;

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
}
