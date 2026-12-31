//! Visible column selection and flexible width solving.

use super::column::Column;
use super::cpu_columns::CpuColumns;
use super::variants::candidates;
use super::widths::{CMD_MIN, NAME_MAX, NAME_MIN};

/// Fixed cost of a column list (fixed widths + one separator between
/// columns); the flex columns (Name/Command/Spark) are counted through
/// their minimums by the layout search.
fn fixed_cost(columns: &[Column]) -> u16 {
    let widths: u16 = columns.iter().filter_map(|c| c.fixed_width()).sum();
    let seps = columns.len().saturating_sub(1) as u16;
    widths + seps
}

/// Choose the visible columns for `inner_width` and their exact cell widths
/// (left to right).
///
/// Drop policy (UX7.3 + UX9.4): the full set is
/// `PID / Name / cpu-spark / CPU… / Mem / User / Command`; the trailing
/// columns drop right-to-left as the area narrows — Command, then User,
/// then Mem, then the total-basis CPU column, then the spark — and only
/// when even `PID / Name / CPU` cannot fit does the table fall back to
/// `PID | CPU%` (and finally `PID` alone).
pub fn layout_columns(
    mode: CpuColumns,
    show_memory: bool,
    show_user: bool,
    show_cmd: bool,
    inner_width: u16,
) -> (Vec<(Column, u16)>, u16) {
    for (set, spark_w) in candidates(mode, show_memory, show_user, show_cmd) {
        let fixed = fixed_cost(&set); // fixed widths + separators
        let has_spark = set.contains(&Column::Spark);
        let has_name = set.contains(&Column::Name);
        let has_cmd = set.contains(&Column::Command);
        let min_needed = fixed
            + if has_spark { spark_w } else { 0 }
            + if has_name { NAME_MIN } else { 0 }
            + if has_cmd { CMD_MIN } else { 0 };
        if min_needed > inner_width {
            continue;
        }
        // Flex budget after the fixed cells and the spark: Name takes a
        // bounded share (at most NAME_MAX), Command takes the rest; without
        // Command the whole budget belongs to Name (the classic behavior).
        let flex = inner_width.saturating_sub(fixed + if has_spark { spark_w } else { 0 });
        let (name_w, cmd_w) = if has_cmd {
            let name_share = (flex / 3).clamp(NAME_MIN, NAME_MAX);
            let name_w = name_share.min(flex.saturating_sub(CMD_MIN).max(NAME_MIN));
            let cmd_w = flex.saturating_sub(name_w);
            (name_w, cmd_w)
        } else if has_name {
            (flex, 0)
        } else {
            (0, 0)
        };
        let widths = set
            .iter()
            .map(|col| {
                let width = match col {
                    Column::Name => name_w,
                    Column::Spark => spark_w,
                    Column::Command => cmd_w,
                    other => other.fixed_width().unwrap_or(0),
                };
                (*col, width)
            })
            .collect();
        return (widths, spark_w);
    }
    (Vec::new(), 0)
}
