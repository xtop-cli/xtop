//! Offscreen test double for `WidgetState` plus the render helpers the
//! widget crates' `#[cfg(test)]` modules share.
//!
//! Gated behind the `testkit` cargo feature; every widget crate enables it
//! in its `[dev-dependencies]` (`xtop-widget-core = { features =
//! ["testkit"] }`), so the double is only compiled for tests and never leaks
//! into a consumer build.
//!
//! [`TinyState`] is the minimal truthful double: `empty()` is a neutral
//! snapshot with empty histories plus the per-widget glyph defaults;
//! `sampled()` adds a little data so the chart paths run too. Tests can add
//! fabricated per-core/per-iface/per-disk data, uid mappings, per-process
//! cpu histories and a `widget_options()` object — the knobs the layout
//! options switch on. The palette is per-slot distinct RGB
//! (`[i*16; 3]` per slot, slot 0 = black, slot 15 = white-ish) so style
//! spot checks can tell roles apart via [`slot_color`].

mod fixtures;
mod terminal;

pub use fixtures::TinyState;
pub use terminal::*;

use std::collections::VecDeque;

use crate::core::plugin_contract::model::{
    CpuInfo, DiskIOInfo, DiskInfo, NetworkInfo, ProcessInfo, SystemInfo, SystemSnapshot,
};
use crate::core::render::glyph::{ChartCharset, WidgetBorders};
use crate::core::render::WidgetState;

impl WidgetState for TinyState {
    fn snapshot(&self) -> Option<&SystemSnapshot> {
        Some(&self.snap)
    }

    fn theme_name(&self) -> &str {
        "test-theme"
    }

    fn theme_fg(&self) -> &[u8; 3] {
        &self.fg
    }

    fn theme_bg(&self) -> &[u8; 3] {
        &self.bg
    }

    fn theme_palette(&self) -> &[[u8; 3]; 16] {
        &self.palette
    }

    fn alerts(&self) -> crate::core::plugin_contract::AlertThresholds {
        self.alerts.clone()
    }

    fn charset(&self, _widget: &str) -> ChartCharset {
        ChartCharset::default()
    }

    fn borders(&self, _widget: &str) -> WidgetBorders {
        WidgetBorders::default()
    }

    fn cpu_history(&self) -> &[VecDeque<(f64, f64)>] {
        &self.cpu_history
    }

    fn mem_history(&self) -> &VecDeque<(f64, f64)> {
        &self.mem_history
    }

    fn net_rx_history(&self) -> &VecDeque<(f64, f64)> {
        &self.net_rx_history
    }

    fn net_tx_history(&self) -> &VecDeque<(f64, f64)> {
        &self.net_tx_history
    }

    fn disk_read_history(&self) -> &VecDeque<(f64, f64)> {
        &self.disk_read_history
    }

    fn disk_write_history(&self) -> &VecDeque<(f64, f64)> {
        &self.disk_write_history
    }

    fn load_history(&self) -> &VecDeque<(f64, f64)> {
        &self.load_history
    }

    fn search_query(&self) -> &str {
        &self.query
    }

    fn process_selected_pid(&self) -> Option<u32> {
        self.selected_pid
    }

    fn process_sort_label(&self) -> &str {
        &self.sort_label
    }

    fn process_sort_desc(&self) -> bool {
        self.sort_desc
    }

    fn layout_name(&self) -> &str {
        "test-layout"
    }

    fn is_searching(&self) -> bool {
        self.searching
    }

    fn fullscreen_label(&self) -> Option<&str> {
        None
    }

    fn sys_info(&self) -> SystemInfo {
        self.snap.sys_info.clone()
    }

    fn process_view(&self) -> Vec<&ProcessInfo> {
        self.processes.iter().collect()
    }

    fn logical_core_count(&self) -> usize {
        self.logical_cores
    }

    fn widget_options(&self) -> Option<&serde_json::Value> {
        self.options.as_ref()
    }

    fn uid_to_name(&self, uid: u32) -> Option<String> {
        self.uid_map.get(&uid).cloned()
    }

    fn process_cpu_history(&self, pid: u32) -> Vec<f64> {
        self.proc_cpu.get(&pid).cloned().unwrap_or_default()
    }
}

pub fn cpu(id: usize, usage: f64, frequency: u64) -> CpuInfo {
    CpuInfo {
        name: format!("cpu{id}"),
        usage,
        cpu_id: id,
        frequency,
        governor: "powersave".into(),
        temp_c: None,
    }
}

pub fn network(name: &str, rx: u64, tx: u64, rx_speed: f64, tx_speed: f64) -> NetworkInfo {
    NetworkInfo {
        name: name.into(),
        received: rx,
        transmitted: tx,
        rx_speed,
        tx_speed,
        ip: vec!["10.0.0.2".into()],
    }
}

/// A neutral snapshot: nothing populated except a small `sys_info`
/// hostname so header has text to draw; every metric zeroed or empty.
pub fn neutral_snapshot() -> SystemSnapshot {
    SystemSnapshot {
        cpus: Vec::new(),
        memory: crate::core::plugin_contract::model::MemoryInfo {
            total: 0,
            used: 0,
            available: 0,
            free: 0,
            percent: 0.0,
        },
        swap: crate::core::plugin_contract::model::SwapInfo {
            total: 0,
            used: 0,
            free: 0,
            percent: 0.0,
        },
        disks: Vec::new(),
        networks: Vec::new(),
        processes: Vec::new(),
        load_avg: crate::core::plugin_contract::model::LoadAvg {
            one: 0.0,
            five: 0.0,
            fifteen: 0.0,
        },
        uptime: 0,
        cpu_temp: 0.0,
        disk_io: Vec::new(),
        batteries: Vec::new(),
        gpus: Vec::new(),
        sys_info: SystemInfo {
            hostname: "testhost".into(),
            os_version: String::new(),
            kernel: String::new(),
            desktop_env: String::new(),
            shell: String::new(),
            cpu_model: None,
            package_power_w: None,
        },
        ..SystemSnapshot::default()
    }
}

/// One fully populated process row (the kernel populates every field).
pub fn process(pid: u32, cpu_usage: f64) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: format!("proc-{pid}"),
        cpu_usage,
        memory: 64 * 1024 * 1024,
        user_id: Some("1000".into()),
        state: "running".into(),
        cmd: format!("proc-{pid}"),
        exe_path: Some(format!("/usr/bin/proc-{pid}")),
        parent_pid: Some(1),
        cmd_full: vec![format!("proc-{pid}")],
        start_time: 0,
        run_time: 60,
        effective_user_id: Some("1000".into()),
        group_id: Some("1000".into()),
        cwd: Some("/".into()),
        thread_count: 2,
        open_files: 3,
        open_files_limit: 1024,
        disk_total_read_bytes: 0,
        disk_total_write_bytes: 0,
        environ: Vec::new(),
        session_id: Some(1),
    }
}

impl TinyState {
    /// A sampled state whose snapshot carries `networks` with the given
    /// names (cumulative bytes and rates grow with the index).
    pub fn sampled_networks(names: &[&str]) -> Self {
        let mut state = Self::sampled();
        state.snap.networks.clear();
        for (i, name) in names.iter().enumerate() {
            let i = i as u64;
            state.snap.networks.push(network(
                name,
                (i + 1) * 1024 * 1024,
                (i + 1) * 512 * 1024,
                (i + 1) as f64 * 40.0,
                (i + 1) as f64 * 20.0,
            ));
        }
        state
    }

    /// A sampled state whose snapshot carries `disks` with the given
    /// mounts (capacity grows with the index).
    pub fn sampled_disks(mounts: &[&str]) -> Self {
        let mut state = Self::sampled();
        state.snap.disks.clear();
        for (i, mount) in mounts.iter().enumerate() {
            let total = (i as u64 + 1) * 250 * 1024 * 1024 * 1024;
            let used = (i as u64 + 1) * 50 * 1024 * 1024 * 1024;
            state.snap.disks.push(DiskInfo {
                mount_point: mount.to_string(),
                total_space: total,
                available_space: total - used,
                used_space: used,
                percent: (used as f64 / total as f64) * 100.0,
                file_system: "ext4".to_string(),
                mount_options: "rw".to_string(),
            });
        }
        state
    }

    /// A sampled state whose snapshot carries per-device disk IO rows.
    pub fn sampled_disk_io(names: &[&str]) -> Self {
        let mut state = Self::sampled();
        state.snap.disk_io.clear();
        for (i, name) in names.iter().enumerate() {
            let i = i as u64;
            state.snap.disk_io.push(DiskIOInfo {
                name: name.to_string(),
                read_bytes: (i + 1) * 1024 * 1024 * 1024,
                write_bytes: (i + 1) * 512 * 1024 * 1024,
                read_speed: (i + 1) as f64 * 50.0,
                write_speed: (i + 1) as f64 * 25.0,
            });
        }
        state
    }
}
