//! CPU basis option and the columns it selects.

use serde_json::Value;

use super::column::Column;
use crate::tui::packs::shared::options::string;

/// How the processes widget expresses per-row CPU usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuColumns {
    /// The classic per-core fraction (`12.5%`), one column.
    Core,
    /// Machine-normalized share (`0.7`/`34`), one column.
    Total,
    /// Both columns side by side (`CPU` core + `CPU%` total).
    Both,
}

impl CpuColumns {
    pub fn from_options(opts: &Value) -> Self {
        match string(opts, "cpu") {
            Some("both") => CpuColumns::Both,
            Some("total") => CpuColumns::Total,
            // `core`, absent or unknown → the classic basis.
            _ => CpuColumns::Core,
        }
    }

    pub fn cpu_cols(self) -> Vec<Column> {
        match self {
            CpuColumns::Core => vec![Column::CpuCore],
            CpuColumns::Total => vec![Column::CpuTotal],
            CpuColumns::Both => vec![Column::CpuCore, Column::CpuTotal],
        }
    }

    /// The column that stands alone when the width only fits one CPU cell.
    pub fn cpu_solo(self) -> Column {
        match self {
            CpuColumns::Total => Column::CpuTotal,
            _ => Column::CpuCore,
        }
    }
}
