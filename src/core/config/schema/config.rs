use serde::{Deserialize, Serialize};

use crate::core::config::keybinding::Keybindings;
use crate::core::layout::LayoutMode;
use crate::core::plugins::runtime::AlertThresholds;

use super::style::UiStyle;

fn default_layout_mode() -> LayoutMode {
    LayoutMode::Dashboard
}

fn default_layer() -> String {
    crate::core::layers::SYSTEM_LAYER.to_string()
}

/// Default alert thresholds (90/90/90), mirroring the pre-contract values.
/// The contract type itself carries no `Default`: config-level defaults are a
/// kernel concern and stay here, next to the persisted schema.
pub fn default_alerts() -> AlertThresholds {
    AlertThresholds {
        cpu_high: 90.0,
        mem_high: 90.0,
        disk_high: 90.0,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub theme: String,
    #[serde(default = "default_layout_mode")]
    pub layout_mode: LayoutMode,
    /// Layout name for custom layouts beyond the 7 built-in LayoutMode variants.
    /// If non-empty, takes precedence over `layout_mode`.
    #[serde(default)]
    pub layout_name: String,
    pub update_interval_ms: u64,
    pub history_points: usize,
    #[serde(default = "default_alerts")]
    pub alerts: AlertThresholds,
    #[serde(default)]
    pub keybindings: Keybindings,
    /// Widget glyph style (chart charset + borders). Optional; defaults to
    /// the classic look.
    #[serde(default)]
    pub style: UiStyle,
    /// Frame effect id (e.g. "scanlines"), consumed by the optional `effects`
    /// feature. Absent or unknown values disable effects; builds without the
    /// feature ignore this key entirely.
    #[serde(default)]
    pub effect: Option<String>,
    /// Plugin ids disabled by the user from the command bar.
    #[serde(default)]
    pub disabled_plugins: Vec<String>,
    /// Active layer for interactive sessions (`system` is the native pack).
    #[serde(default = "default_layer")]
    pub layer: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "x".to_string(),
            layout_mode: LayoutMode::Dashboard,
            layout_name: String::new(),
            update_interval_ms: 1000,
            history_points: 100,
            alerts: default_alerts(),
            keybindings: Keybindings::default(),
            style: UiStyle::default(),
            effect: None,
            disabled_plugins: Vec::new(),
            layer: default_layer(),
        }
    }
}
