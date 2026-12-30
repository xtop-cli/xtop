//! Classic ratatui load-history chart fallback.

use crate::core::pack::glyph::{marker_for, to_color};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::ROLE_DIM;
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

pub(super) fn legacy_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    plot: Rect,
    load_hist: &[(f64, f64)],
    cores: f64,
) {
    let palette = state.theme_palette();
    let dataset = Dataset::default()
        .name("Load")
        .marker(marker_for(state.charset("sensors")))
        .graph_type(GraphType::Line)
        .style(Style::default().fg(to_color(palette[2])))
        .data(load_hist);
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        plot,
        vec![dataset],
        crate::tui::packs::shared::util::x_bounds(load_hist),
        [0.0, cores],
        vec!["0".into(), format!("{cores:.1}")],
        to_color(palette[ROLE_DIM]),
    );
}
