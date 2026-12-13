//! Classic ratatui chart path for the `dot`/`bar` charsets.

use crate::core::render::glyph::{marker_for, to_color};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::util::{ROLE_DIM, ROLE_RX, ROLE_TX};
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

/// Legacy ratatui chart path for the `dot`/`bar` charsets (RX/TX role
/// colors, machine-wide histories).
#[allow(clippy::too_many_arguments)]
pub(crate) fn legacy_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    rx_data: &[(f64, f64)],
    tx_data: &[(f64, f64)],
    y_max: f64,
) {
    let palette = state.theme_palette();
    let datasets = vec![
        Dataset::default()
            .name("RX")
            .marker(marker_for(state.charset("network")))
            .graph_type(GraphType::Line)
            .style(Style::default().fg(to_color(palette[ROLE_RX])))
            .data(rx_data),
        Dataset::default()
            .name("TX")
            .marker(marker_for(state.charset("network")))
            .graph_type(GraphType::Line)
            .style(Style::default().fg(to_color(palette[ROLE_TX])))
            .data(tx_data),
    ];
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        area,
        datasets,
        crate::tui::packs::shared::util::x_bounds(rx_data),
        [0.0, y_max],
        vec![
            "0".into(),
            format!("{:.0}", y_max / 2.0),
            format!("{:.0}", y_max),
        ],
        to_color(palette[ROLE_DIM]),
    );
}
