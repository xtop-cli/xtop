//! CPU chart-style option.

use serde_json::Value;

use super::value::string;

/// A parsed chart-style choice for the cpu widget history area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuChart {
    /// One machine-wide average line over every core history (the default).
    Average,
    /// One history line per shown core, colored from the series ramp.
    PerCore,
}

impl CpuChart {
    /// `"per-core"` selects the per-core view; any other/missing value keeps
    /// the average view (unknown values fall back, never break rendering).
    pub fn from_options(options: Option<&Value>, key: &str) -> Self {
        match options.and_then(|o| string(o, key)) {
            Some("per-core") => CpuChart::PerCore,
            _ => CpuChart::Average,
        }
    }
}
