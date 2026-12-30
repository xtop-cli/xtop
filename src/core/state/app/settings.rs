//! Alerts, theme and layout selection/apply methods for [`AppState`].

use super::AppState;
use crate::core::layout::{layout_mode_for_name, LayoutDef, LayoutMode};
use crate::core::plugins::runtime::AlertThresholds;
use crate::core::state::view::FullScreenWidget;

impl AppState {
    /// Set alert thresholds.
    pub fn set_alert_thresholds(&mut self, cpu: f64, mem: f64, disk: f64) {
        self.alerts = AlertThresholds {
            cpu_high: cpu,
            mem_high: mem,
            disk_high: disk,
        };
    }

    /// Switch to a theme by name. Returns true if found.
    pub fn set_theme_by_name(&mut self, name: &str) -> bool {
        if let Some(idx) = self.themes.iter().position(|t| t.name == name) {
            self.selected_theme_index = idx;
            self.apply_theme();
            true
        } else {
            false
        }
    }

    /// Switch to a layout by name. Returns true if found.
    pub fn set_layout_by_name(&mut self, name: &str) -> bool {
        if let Some(idx) = self.layout_defs.iter().position(|l| l.name == name) {
            self.layout_index = idx;
            self.sync_layout_mode();
            self.full_screen_widget = FullScreenWidget::None;
            true
        } else {
            false
        }
    }

    pub fn current_layout(&self) -> &LayoutDef {
        &self.layout_defs[self.layout_index]
    }

    /// The layout mode matching the current definition. Custom layouts fall
    /// back to the previously active mode (they are addressed by name).
    ///
    /// External layouts make index-based mode inference invalid: only an
    /// explicit built-in name selects a mode, everything else keeps the
    /// previous mode.
    pub fn save_layout_mode(&self) -> LayoutMode {
        match self.layout_defs.get(self.layout_index) {
            Some(def) => layout_mode_for_name(&def.name, self.layout_mode),
            None => LayoutMode::Dashboard,
        }
    }

    pub(crate) fn sync_layout_mode(&mut self) {
        self.layout_mode = self.save_layout_mode();
    }

    pub fn next_theme(&mut self) {
        self.selected_theme_index = (self.selected_theme_index + 1) % self.themes.len();
        self.apply_theme();
    }

    pub fn previous_theme(&mut self) {
        if self.selected_theme_index == 0 {
            self.selected_theme_index = self.themes.len() - 1;
        } else {
            self.selected_theme_index -= 1;
        }
        self.apply_theme();
    }

    pub(crate) fn apply_theme(&mut self) {
        self.current_theme = self.themes[self.selected_theme_index].clone();
    }

    pub fn next_layout(&mut self) {
        if self.layout_defs.is_empty() {
            return;
        }
        self.layout_index = (self.layout_index + 1) % self.layout_defs.len();
        self.sync_layout_mode();
        self.full_screen_widget = FullScreenWidget::None;
    }

    pub fn current_layout_name(&self) -> &str {
        &self.layout_defs[self.layout_index].name
    }
}
