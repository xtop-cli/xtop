use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use crate::core::layout::model::LayoutDef;

/// The built-in layout modes. Layouts outside these seven — downloaded
/// `detail_*` preset extras (DR-UX6) and user layouts — are not represented
/// here: they are addressed by name through [`LayoutDef::name`] and keep the
/// mode of the previously active built-in for degradation purposes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum LayoutMode {
    Dashboard,
    Vertical,
    Horizontal,
    CpuFocus,
    MemoryFocus,
    NetworkFocus,
    ProcessFocus,
}

/// Names of the built-in layout modes, in default palette order.
pub const LAYOUT_MODE_NAMES: &[&str] = &[
    "Dashboard",
    "Vertical",
    "Horizontal",
    "CPU Focus",
    "Memory Focus",
    "Network Focus",
    "Process Focus",
];

impl LayoutMode {
    #[cfg(test)]
    pub fn next(self) -> Self {
        match self {
            Self::Dashboard => Self::Vertical,
            Self::Vertical => Self::Horizontal,
            Self::Horizontal => Self::CpuFocus,
            Self::CpuFocus => Self::MemoryFocus,
            Self::MemoryFocus => Self::NetworkFocus,
            Self::NetworkFocus => Self::ProcessFocus,
            Self::ProcessFocus => Self::Dashboard,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Vertical => "Vertical",
            Self::Horizontal => "Horizontal",
            Self::CpuFocus => "CPU Focus",
            Self::MemoryFocus => "Memory Focus",
            Self::NetworkFocus => "Network Focus",
            Self::ProcessFocus => "Process Focus",
        }
    }

    /// Resolve a layout mode from a display name (as stored in a
    /// [`LayoutDef`]); `None` for custom layouts outside the built-ins.
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "Dashboard" => Some(Self::Dashboard),
            "Vertical" => Some(Self::Vertical),
            "Horizontal" => Some(Self::Horizontal),
            "CPU Focus" => Some(Self::CpuFocus),
            "Memory Focus" => Some(Self::MemoryFocus),
            "Network Focus" => Some(Self::NetworkFocus),
            "Process Focus" => Some(Self::ProcessFocus),
            _ => None,
        }
    }
}
