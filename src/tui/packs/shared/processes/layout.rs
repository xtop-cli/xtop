//! Process column types, the drop ladder and option parsing.

use serde_json::Value;

use crate::tui::packs::shared::options::string;

/// Fixed column widths (UX7.3).
pub const PID_W: u16 = 7;
pub const CPU_W: u16 = 6;
pub const MEM_W: u16 = 10;
pub const USER_W: u16 = 9;
/// Minimum Command width before the column drops (UX9.4): the Command cell
/// is flexible — it takes the row remainder after Name's share — but never
/// below this floor.
pub const CMD_MIN: u16 = 10;
/// Name keeps at most this much of the row; the Command column gets the rest.
pub const NAME_MAX: u16 = 24;
/// Preferred spark width (UX9.4); degrades to [`SPARK_W_MIN`] when the row
/// cannot fit the wider spark.
pub const SPARK_W_MAX: u16 = 4;
/// Minimum spark width.
pub const SPARK_W_MIN: u16 = 2;
/// Minimum Name width before columns start dropping.
pub const NAME_MIN: u16 = 6;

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
    /// [`layout_columns`]).
    pub fn fixed_width(self) -> Option<u16> {
        match self {
            Column::Pid => Some(PID_W),
            Column::Name | Column::Spark | Column::Command => None,
            Column::CpuCore | Column::CpuTotal => Some(CPU_W),
            Column::Mem => Some(MEM_W),
            Column::User => Some(USER_W),
        }
    }
}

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
    let cpu_cols = mode.cpu_cols();
    let cpu_solo = mode.cpu_solo();
    // Optional columns in row order (all right of the cpu columns).
    let mut extras: Vec<Column> = Vec::new();
    if show_memory {
        extras.push(Column::Mem);
    }
    if show_user {
        extras.push(Column::User);
    }
    if show_cmd {
        extras.push(Column::Command);
    }

    // Candidate rows in preference order. `(cols, spark_w)`: the spark's
    // own width degrades from 4 to 2 before a column is dropped.
    let mut variants: Vec<(Vec<Column>, u16)> = Vec::new();
    for cut in (0..=extras.len()).rev() {
        for spark_w in [SPARK_W_MAX, SPARK_W_MIN] {
            let mut cols = vec![Column::Pid, Column::Name, Column::Spark];
            cols.extend(cpu_cols.iter().copied());
            cols.extend(extras[..cut].iter().copied());
            variants.push((cols, spark_w));
        }
    }
    if mode == CpuColumns::Both {
        // The total-basis column yields before the spark…
        variants.push((
            vec![Column::Pid, Column::Name, Column::CpuCore, Column::CpuTotal],
            0,
        ));
        // …and then the spark yields before the core column.
        for spark_w in [SPARK_W_MAX, SPARK_W_MIN] {
            variants.push((
                vec![Column::Pid, Column::Name, Column::Spark, Column::CpuCore],
                spark_w,
            ));
        }
    }
    variants.push((vec![Column::Pid, Column::Name, cpu_solo], 0));
    variants.push((vec![Column::Pid, cpu_solo], 0));
    variants.push((vec![Column::Pid], 0));

    for (set, spark_w) in variants {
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

/// Resolve the `columns` option object (all three default `true`).
pub fn column_toggles(opts: Option<&Value>) -> (bool, bool, bool) {
    let Some(obj) = opts
        .and_then(|o| o.get("columns"))
        .and_then(Value::as_object)
    else {
        return (true, true, true);
    };
    let memory = obj.get("memory").and_then(Value::as_bool).unwrap_or(true);
    let user = obj.get("user").and_then(Value::as_bool).unwrap_or(true);
    let cmd = obj.get("cmd").and_then(Value::as_bool).unwrap_or(true);
    (memory, user, cmd)
}

/// Which column carries the sort marker, from the kernel's sort label
/// (`"PID"`, `"Name"`, `"Mem"`, `"CPU%"`). CPU sorts on the raw per-process
/// value, so the core-basis column is marked whenever it exists; in
/// total-only mode the total column is the CPU column.
pub fn sorted_column(sort_label: &str, mode: CpuColumns, show_memory: bool) -> Option<Column> {
    match sort_label {
        "PID" => Some(Column::Pid),
        "Name" => Some(Column::Name),
        "CPU%" => match mode {
            CpuColumns::Core => Some(Column::CpuCore),
            CpuColumns::Total => Some(Column::CpuTotal),
            CpuColumns::Both => Some(Column::CpuCore),
        },
        "Mem" if show_memory => Some(Column::Mem),
        _ => None,
    }
}

/// Window start around the selected index (selection always visible; page
/// jumps keep ~half a screen of context).
pub fn window_start(sel_idx: usize, n: usize, view_h: usize) -> usize {
    if n <= view_h {
        0
    } else {
        (sel_idx.saturating_sub(view_h / 2)).min(n - view_h)
    }
}
