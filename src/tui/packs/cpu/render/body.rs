//! Per-core grid drawing and leftover-row dispatch.

use crate::core::pack::glyph::ChartCharset;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::options::CpuChart;
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::CpuInfo;

use crate::tui::packs::cpu::options::{TempPref, CHART_MIN_WIDTH};
use crate::tui::packs::cpu::rows::draw_grid;

use super::history::draw_leftover;
use super::layout::plan_grid;
use super::plot::{build_plot, shown_max_temp};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_body(
    f: &mut Frame,
    state: &dyn WidgetState,
    shown: &[&CpuInfo],
    inner: Rect,
    show_freq: bool,
    temp_pref: TempPref,
    chart_mode: CpuChart,
    charset: ChartCharset,
) {
    let count = shown.len();
    let plan = plan_grid(shown, inner.width, inner.height, show_freq, temp_pref);

    draw_grid(
        f,
        state,
        shown,
        inner,
        plan.rows_per_col,
        plan.cols,
        plan.col_w,
        plan.gutter,
        plan.label_w,
        plan.prefix_w,
        plan.use_freq,
        plan.use_temp,
        charset,
    );

    // --- unified row + history in the leftover rows (UX9.5) ---------------
    let grid_rows = plan.rows_per_col.min(plan.avail);
    let leftover = plan.avail - grid_rows;
    if leftover == 0 {
        return;
    }
    let plot = build_plot(state, shown, chart_mode);
    let max_temp = plan.temp_on.then(|| shown_max_temp(shown)).flatten();
    draw_leftover(
        f,
        state,
        inner,
        grid_rows,
        leftover as u16,
        inner.width >= CHART_MIN_WIDTH,
        count,
        plot.as_ref(),
        max_temp,
        charset,
    );
}
