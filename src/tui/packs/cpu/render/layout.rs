//! Per-core grid geometry and extra-cell selection.

use xtop_addon_api::model::CpuInfo;

use crate::tui::packs::cpu::options::{TempPref, BAR_MIN_WIDTH, PCT_WIDTH};
use crate::tui::packs::cpu::rows::fit_extras;

pub(super) struct GridPlan {
    pub rows_per_col: usize,
    pub cols: u16,
    pub col_w: u16,
    pub gutter: u16,
    pub label_w: u16,
    pub prefix_w: u16,
    pub use_freq: bool,
    pub use_temp: bool,
    pub temp_on: bool,
    pub avail: usize,
}

pub(super) fn plan_grid(
    shown: &[&CpuInfo],
    inner_width: u16,
    inner_height: u16,
    show_freq: bool,
    temp_pref: TempPref,
) -> GridPlan {
    let count = shown.len();

    // Frequency/temperature cells appear when asked for and at least one
    // shown core reports the datum (rows stay aligned either way; temps are
    // never fabricated).
    let freq_on = show_freq && shown.iter().any(|c| c.frequency > 0);
    let temps_exist = shown.iter().any(|c| c.temp_c.is_some());
    let temp_on = temp_pref != TempPref::Off && temps_exist;

    // Fixed row prefix: label | percent. Extras right of the percent are the
    // frequency cell, then the gradient bar, then the temperature cell at
    // the column's right end; extras yield to the bar when the column is
    // narrow (temperature first — frequency is the UX2 option).
    let label_w = shown
        .iter()
        .map(|c| format!("CPU{}", c.cpu_id).len() as u16)
        .max()
        .unwrap_or(4);
    let prefix_w = label_w + 1 + PCT_WIDTH + 1;

    // Two columns only when each column keeps its minimum row width (plus a
    // one-column gutter between the columns) — extras are re-fitted to the
    // surviving column width.
    let two_col_w = inner_width.saturating_sub(1) / 2;
    let cols = if prefix_w + BAR_MIN_WIDTH <= two_col_w {
        2
    } else {
        1
    };
    let gutter = cols - 1;
    let col_w = (inner_width - gutter) / cols;
    let (use_freq, use_temp) = if cols == 2 {
        fit_extras(two_col_w, prefix_w, freq_on, temp_on)
    } else {
        fit_extras(col_w, prefix_w, freq_on, temp_on)
    };

    let per_col = count.div_ceil(cols as usize);
    let avail = inner_height as usize;
    // Rows never exceed the area; leftover rows belong to the history.
    let rows_per_col = per_col.min(avail);
    GridPlan {
        rows_per_col,
        cols,
        col_w,
        gutter,
        label_w,
        prefix_w,
        use_freq,
        use_temp,
        temp_on,
        avail,
    }
}
