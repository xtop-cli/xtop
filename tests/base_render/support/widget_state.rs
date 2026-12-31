use std::collections::VecDeque;

use xtop::core::pack::{ChartCharset, WidgetBorders, WidgetState};
use xtop::core::plugins::runtime::AlertThresholds;
use xtop_addon_api::model::{ProcessInfo, SystemInfo, SystemSnapshot};

use super::state::TestState;

impl WidgetState for TestState {
    fn snapshot(&self) -> Option<&SystemSnapshot> {
        self.snap.as_ref()
    }
    fn theme_name(&self) -> &str {
        "test"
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
        AlertThresholds {
            cpu_high: 90.0,
            mem_high: 90.0,
            disk_high: 90.0,
        }
    }
    fn charset(&self, _widget: &str) -> ChartCharset {
        ChartCharset::Braille
    }
    fn borders(&self, _widget: &str) -> WidgetBorders {
        WidgetBorders::Native
    }
    fn cpu_history(&self) -> &[VecDeque<(f64, f64)>] {
        &self.cpu_history
    }
    fn mem_history(&self) -> &VecDeque<(f64, f64)> {
        &self.mem_history
    }
    fn net_rx_history(&self) -> &VecDeque<(f64, f64)> {
        &self.other_history
    }
    fn net_tx_history(&self) -> &VecDeque<(f64, f64)> {
        &self.other_history
    }
    fn search_query(&self) -> &str {
        ""
    }
    fn process_selected_pid(&self) -> Option<u32> {
        Some(1234)
    }
    fn process_sort_label(&self) -> &str {
        "CPU"
    }
    fn layout_name(&self) -> &str {
        "Base"
    }
    fn is_searching(&self) -> bool {
        false
    }
    fn fullscreen_label(&self) -> Option<&str> {
        None
    }
    fn sys_info(&self) -> SystemInfo {
        self.snap
            .as_ref()
            .map(|snap| snap.sys_info.clone())
            .unwrap_or_default()
    }
    fn process_view(&self) -> Vec<&ProcessInfo> {
        self.snap
            .as_ref()
            .map(|snap| snap.processes.iter().collect())
            .unwrap_or_default()
    }
    fn logical_core_count(&self) -> usize {
        4
    }
    fn widget_options(&self) -> Option<&serde_json::Value> {
        None
    }
}
