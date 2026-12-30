//! Processes widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::processes::{CPU_W, PID_W};
use crate::tui::packs::shared::util::{
    draw_frame, resolved_charset, Painter, ROLE_ACCENT, ROLE_DIM,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::processes::options::tree;
use crate::tui::packs::processes::tree::tree_entries;

use super::header::draw_header;
use super::layout::plan_table;
use super::rows::draw_rows;
use super::scrollbar::draw_scrollbar;
use super::title::frame_title;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let palette = state.theme_palette();
    let accent = to_color(palette[ROLE_ACCENT]);
    let charset = resolved_charset(state, "processes", opts);
    let title = frame_title(state);

    let inner = draw_frame(f, state, "processes", opts, title, fg, bg, area);
    if inner.width < PID_W + 1 + CPU_W || inner.height == 0 {
        return;
    }
    let items = state.process_view();
    let entries = tree_entries(&items, tree(opts));
    let Some(plan) = plan_table(state, opts, inner, &items, &entries) else {
        return;
    };
    let dim = to_color(palette[ROLE_DIM]);
    let mut painter = Painter::new(f.buffer_mut());
    draw_header(
        &mut painter,
        inner,
        &plan.segments,
        plan.mode,
        plan.sorted_col,
        plan.direction,
        plan.content_w,
        accent,
        dim,
    );
    draw_rows(
        &mut painter,
        state,
        inner,
        &items,
        &entries,
        &plan.segments,
        plan.start,
        plan.view_h,
        plan.content_w,
        plan.selected,
        plan.cores,
        charset,
        &plan.query,
        accent,
        bg,
        fg,
        dim,
        plan.zebra,
        plan.spark_w,
    );
    if plan.windowed {
        draw_scrollbar(
            &mut painter,
            inner,
            plan.start,
            plan.n,
            plan.view_h,
            accent,
            dim,
        );
    }
}
