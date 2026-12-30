//! Persisted configuration schema.
//!
//! The on-disk config of the app. Theme and layout names are plain strings
//! here; the schema types stay independent of the runtime state.

// Glyph style enums are shared ecosystem-wide (kernel + widget packs).
pub use crate::core::pack::{ChartCharset, WidgetBorders};
// Alert thresholds are contract data (DR-1): the plugin-api type is serde
// compatible under the exact keys this config used before (`cpu_high`,
// `mem_high`, `disk_high`), so the persisted JSON stays byte-compatible.
pub use crate::core::plugins::runtime::AlertThresholds;

mod config;
mod style;

pub use config::{default_alerts, Config};
pub use style::{UiStyle, WidgetStyle};
