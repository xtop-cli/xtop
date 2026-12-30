//! Classic ratatui chart path for the `dot`/`bar` charsets.

use crate::core::pack::glyph::{marker_for, to_color};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{ROLE_DIM, ROLE_GOOD};
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

pub(super) fn legacy_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    history: &[(f64, f64)],
    y_max: f64,
) {
    let palette = state.theme_palette();
    let dataset = Dataset::default()
        .name("Load")
        .marker(marker_for(state.charset("summary")))
        .graph_type(GraphType::Line)
        .style(Style::default().fg(to_color(palette[ROLE_GOOD])))
        .data(history);
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        area,
        vec![dataset],
        crate::tui::packs::shared::util::x_bounds(history),
        [0.0, y_max],
        vec!["0".into(), format!("{y_max:.1}")],
        to_color(palette[ROLE_DIM]),
    );
}
