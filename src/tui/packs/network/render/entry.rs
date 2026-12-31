//! Network widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{
    draw_frame, resolved_charset, Painter, ROLE_DIM, ROLE_FG, ROLE_RX, ROLE_TX,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::network::aggregate::aggregate_lines;
use crate::tui::packs::network::rows::draw_rows;
use crate::tui::packs::network::selection::resolve_selection;

use super::history::draw_history;
use super::layout::{CHART_MIN_WIDTH, ROWS_MIN_WIDTH};

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());

    let inner = draw_frame(f, state, "network", opts, "Network", fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let Some(snap) = state.snapshot() else {
        return;
    };
    if snap.networks.is_empty() {
        return;
    }
    let selected = resolve_selection(&snap.networks, opts);
    let charset = resolved_charset(state, "network", opts);
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);

    // --- history chart in the leftover rows --------------------------------
    // The histories are read first so the rows know whether the chart below
    // can run: when it cannot (empty history, too narrow), the rows expand
    // into the whole box instead of leaving a dead two-row gap.
    let rx_data: Vec<(f64, f64)> = state.net_rx_history().iter().copied().collect();
    let tx_data: Vec<(f64, f64)> = state.net_tx_history().iter().copied().collect();
    let chart_ready = rx_data.len() >= 2 && tx_data.len() >= 2;
    let chart_reserve = if chart_ready && inner.width >= CHART_MIN_WIDTH && inner.height >= 3 {
        2
    } else {
        0
    };

    // --- rows ---------------------------------------------------------------
    let y = {
        let mut painter = Painter::new(f.buffer_mut());
        draw_rows(&mut painter, state, inner, &selected, chart_reserve)
    };

    let leftover = (inner.y + inner.height).saturating_sub(y);
    if leftover == 0 {
        return;
    }
    if !chart_ready {
        // The aggregate history is still filling (or the contract does not
        // track it): live aggregate RX/TX lines consume the leftover rows
        // instead of dead space between the rows and the frame.
        if inner.width >= ROWS_MIN_WIDTH {
            let rx_color = to_color(palette[ROLE_RX]);
            let tx_color = to_color(palette[ROLE_TX]);
            let fg_color = to_color(palette[ROLE_FG]);
            let mut painter = Painter::new(f.buffer_mut());
            aggregate_lines(
                &mut painter,
                inner,
                y,
                &selected,
                rx_color,
                tx_color,
                fg_color,
                leftover.min(2),
            );
        }
        return;
    }
    draw_history(
        f, state, inner, y, palette, dim, charset, &rx_data, &tx_data,
    );
}
