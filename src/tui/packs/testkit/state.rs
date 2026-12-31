//! `WidgetState` implementation for `TinyState`.

use std::collections::VecDeque;

use crate::core::pack::glyph::{ChartCharset, WidgetBorders};
use crate::core::pack::WidgetState;
use crate::core::plugins::runtime::AlertThresholds;
use xtop_addon_api::model::{ProcessInfo, SystemInfo, SystemSnapshot};

use super::fixtures::TinyState;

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
    fn alerts(&self) -> AlertThresholds {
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
