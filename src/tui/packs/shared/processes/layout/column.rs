//! Table column variants and their display metadata.

use super::cpu_columns::CpuColumns;

/// A table column in draw order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Pid,
    Name,
    /// The per-process cpu braille spark (history glyphs).
    Spark,
    /// The per-core CPU column (`12.5%` cells).
    CpuCore,
    /// The total-basis CPU column (`0.7`/`34` cells).
    CpuTotal,
    Mem,
    User,
    /// The full command line (UX9.4).
    Command,
}

impl Column {
    pub fn label(self, mode: CpuColumns) -> &'static str {
        match self {
            Column::Pid => "PID",
            Column::Name => "Name",
            Column::Spark => "cpu",
            Column::CpuCore if mode == CpuColumns::Both => "CPU",
            Column::CpuCore => "CPU%",
            Column::CpuTotal => "CPU%",
            Column::Mem => "Mem",
            Column::User => "User",
            Column::Command => "Command",
        }
    }

    /// Fixed cell width. Name, Spark and Command are flexible and handled
    /// by the layout (Command shares the row with Name, see
    /// [`layout_columns`](super::fit::layout_columns)).
    pub fn fixed_width(self) -> Option<u16> {
        match self {
            Column::Pid => Some(super::widths::PID_W),
            Column::Name | Column::Spark | Column::Command => None,
            Column::CpuCore | Column::CpuTotal => Some(super::widths::CPU_W),
            Column::Mem => Some(super::widths::MEM_W),
            Column::User => Some(super::widths::USER_W),
        }
    }
}
