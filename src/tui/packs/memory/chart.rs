//! Classic ratatui chart path for the `dot`/`bar` charsets.

use crate::core::render::glyph::{marker_for, to_color};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::util::ROLE_DIM;
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

pub(crate) fn legacy_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    history: &[(f64, f64)],
) {
    let palette = state.theme_palette();
    let dataset = Dataset::default()
        .name("RAM Usage")
        .marker(marker_for(state.charset("memory")))
        .graph_type(GraphType::Line)
        .style(Style::default().fg(to_color(palette[2])))
        .data(history);
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        area,
        vec![dataset],
        crate::tui::packs::shared::util::x_bounds(history),
        [0.0, 100.0],
        vec!["0%".into(), "50%".into(), "100%".into()],
        to_color(palette[ROLE_DIM]),
    );
}
