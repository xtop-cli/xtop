//! Native `base` widget: the sinf-backed interface shipped by the kernel.
//! It draws from [`crate::core::render::WidgetState`] only (snapshot, theme,
//! history), never the optional widget packs. Below 60x20 it switches to a
//! compact one-line-per-section view readable down to the 40x8 floor.

use crate::core::render::glyph::{border_for, to_color};
use crate::core::render::WidgetState;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

mod compact;
mod cpu;
mod format;
mod full;

const WIDGET_NAME: &str = "base";
const ROLE_ALERT: usize = 1;
const ROLE_GOOD: usize = 2;
const ROLE_WARN: usize = 3;
const ROLE_RX: usize = 4;
const ROLE_TX: usize = 5;
const ROLE_ACCENT: usize = 6;
const ROLE_DIM: usize = 8;

struct Palette {
    fg: Color,
    dim: Color,
    accent: Color,
    good: Color,
    warn: Color,
    alert: Color,
    rx: Color,
    tx: Color,
}

impl Palette {
    fn new(state: &dyn WidgetState) -> Self {
        let p = state.theme_palette();
        Self {
            fg: to_color(*state.theme_fg()),
            dim: to_color(p[ROLE_DIM]),
            accent: to_color(p[ROLE_ACCENT]),
            good: to_color(p[ROLE_GOOD]),
            warn: to_color(p[ROLE_WARN]),
            alert: to_color(p[ROLE_ALERT]),
            rx: to_color(p[ROLE_RX]),
            tx: to_color(p[ROLE_TX]),
        }
    }

    fn level(&self, pct: f64, alert_at: f64) -> Color {
        if pct >= alert_at {
            self.alert
        } else if pct >= 50.0 {
            self.warn
        } else {
            self.good
        }
    }
}

/// Render the native base interface into `area`.
pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let colors = Palette::new(state);
    let Some(snap) = state.snapshot() else {
        let waiting = Paragraph::new("xtop — waiting for the first sample")
            .style(Style::default().fg(colors.fg));
        f.render_widget(waiting, area);
        return;
    };
    if area.width < 60 || area.height < 20 {
        compact::render_compact(f, state, snap, area, &colors);
    } else {
        full::render_full(f, state, snap, area, &colors);
    }
}

fn section(state: &dyn WidgetState, title: impl Into<String>, colors: &Palette) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_set(border_for(state.borders(WIDGET_NAME)))
        .border_style(Style::default().fg(colors.dim))
        .title(Line::from(Span::styled(
            format!(" {} ", title.into()),
            Style::default()
                .fg(colors.accent)
                .add_modifier(Modifier::BOLD),
        )))
}

fn sep(colors: &Palette) -> Span<'static> {
    Span::styled(" │ ", Style::default().fg(colors.dim))
}
