//! Memory widget entry point and section-row composition.

use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{
    draw_frame, format_bytes, resolved_charset, truncate_chars, Painter, ROLE_ALERT, ROLE_DIM,
    ROLE_FG,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::memory::chart::legacy_chart;
use crate::tui::packs::memory::meters::{meter_role, meter_row};
use crate::tui::packs::memory::options::{
    avail_percent, selected_sections, CHART_MIN_WIDTH, SUMMARY_MAX_WIDTH,
};

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let Some(snap) = state.snapshot() else {
        return;
    };

    let mem_alert = snap.memory.percent > state.alerts().mem_high;
    let mut title = "Memory".to_string();
    if mem_alert {
        title = format!("Memory ⚠ {:.0}%", snap.memory.percent);
    }

    let inner = draw_frame(f, state, "memory", opts, title, fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let (show_memory, show_available, show_swap) = selected_sections(opts);
    let charset = resolved_charset(state, "memory", opts);
    let palette = state.theme_palette();
    let fg_color = to_color(palette[ROLE_FG]);

    // Very narrow boxes collapse to one summary line with both meters.
    if inner.width < SUMMARY_MAX_WIDTH {
        let mut text = String::new();
        if show_memory {
            text.push_str(&format!("RAM {:.0}%", snap.memory.percent));
        }
        if show_available && avail_percent(&snap.memory).is_some() {
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(&format!("AVL {:.0}%", avail_percent(&snap.memory).unwrap()));
        }
        if show_swap {
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(&format!("SWP {:.0}%", snap.swap.percent));
        }
        let mut painter = Painter::new(f.buffer_mut());
        painter.text(
            inner.x,
            inner.y,
            &truncate_chars(&text, inner.width as usize),
            Style::default().fg(fg_color),
        );
        return;
    }

    // The RAM free-share history (UX9.6): the kernel tracks the used
    // percent; the free share is derived honestly as `100 - used` per
    // sample and drives the RAM row's free braille spark.
    let free_hist: Option<Vec<f64>> = {
        let hist = state.mem_history();
        (hist.len() >= 2).then(|| {
            hist.iter()
                .map(|&(_, used)| (100.0 - used).clamp(0.0, 100.0))
                .collect()
        })
    };

    let y = {
        let mut painter = Painter::new(f.buffer_mut());
        let mut y = inner.y;
        if show_memory {
            y = meter_row(
                &mut painter,
                inner,
                y,
                "RAM",
                snap.memory.used,
                snap.memory.total,
                snap.memory.percent,
                meter_role(snap.memory.percent, state.alerts().mem_high),
                palette,
                charset,
                Some(snap.memory.free),
                free_hist.as_deref(),
                state.alerts().mem_high,
            );
        }
        if show_available {
            if let Some(avail_pct) = avail_percent(&snap.memory) {
                // The available bar mirrors the used percentage inverted:
                // little headroom left reads alert, half or less warn, more
                // than half good (same gauge ramp, inverted input).
                let role = meter_role((100.0 - avail_pct).max(0.0), state.alerts().mem_high);
                y = meter_row(
                    &mut painter,
                    inner,
                    y,
                    "AVL",
                    snap.memory.available,
                    snap.memory.total,
                    avail_pct,
                    role,
                    palette,
                    charset,
                    None,
                    None,
                    state.alerts().mem_high,
                );
            }
        }
        if show_swap {
            let pct = snap.swap.percent;
            let role = if pct > state.alerts().mem_high {
                ROLE_ALERT
            } else {
                meter_role(pct, state.alerts().mem_high)
            };
            y = meter_row(
                &mut painter,
                inner,
                y,
                "SWP",
                snap.swap.used,
                snap.swap.total,
                pct,
                role,
                palette,
                charset,
                Some(snap.swap.free),
                None,
                state.alerts().mem_high,
            );
        }
        y
    };

    // Extended sinf memory details: one dim line with the page-cache/buffer
    // share and the memory PSI when the kernel exposes it. The line is only
    // drawn when at least one field is meaningful (nonzero cache/buffers,
    // measurable pressure or a zram device); the chart below keeps whatever
    // rows remain.
    let y = if let Some(details) = &snap.details.memory {
        let leftover = (inner.y + inner.height).saturating_sub(y);
        let cache = details.cached + details.buffers;
        let pressure = details
            .memory_pressure
            .filter(|pressure| pressure.avg10 > 0.0);
        let has_zram = !details.zram.is_empty();
        if (cache > 0 || pressure.is_some() || has_zram) && leftover > 2 && inner.width >= 20 {
            let mut parts = Vec::new();
            if cache > 0 {
                parts.push(format!("cache {}", format_bytes(cache)));
            }
            if let Some(pressure) = pressure {
                parts.push(format!("psi {:.1}%", pressure.avg10));
            }
            if has_zram {
                parts.push(format!("zram {}", details.zram.len()));
            }
            let line = parts.join(" · ");
            let mut painter = Painter::new(f.buffer_mut());
            painter.text(
                inner.x,
                y,
                &truncate_chars(&line, inner.width as usize),
                Style::default().fg(to_color(palette[ROLE_DIM])),
            );
            y + 1
        } else {
            y
        }
    } else {
        y
    };

    // --- RAM history chart in the leftover rows -----------------------------
    let leftover = (inner.y + inner.height).saturating_sub(y);
    if leftover == 0 || inner.width < CHART_MIN_WIDTH {
        return;
    }
    let history: Vec<(f64, f64)> = state.mem_history().iter().copied().collect();
    if history.len() < 2 {
        return;
    }

    if leftover >= 3 && chart::engine_charset(charset) {
        let mut painter = Painter::new(f.buffer_mut());
        let style = Style::default().fg(to_color(palette[ROLE_DIM]));
        for x in inner.x..inner.x + inner.width {
            painter.put(x, y, '─', style);
        }
    }
    let plot_h = if leftover >= 3 && chart::engine_charset(charset) {
        leftover - 1
    } else {
        leftover
    };
    let plot = Rect::new(inner.x, y + leftover - plot_h, inner.width, plot_h);
    let spec = chart::Spec {
        series: &[chart::Series {
            values: &history,
            role: None,
        }],
        y_max: 100.0,
        alert_at: state.alerts().mem_high,
    };
    let engine_drew = {
        let mut painter = Painter::new(f.buffer_mut());
        chart::draw(&mut painter, palette, plot, charset, &spec)
    };
    if !engine_drew && plot_h >= 2 {
        legacy_chart(f, state, plot, &history);
    }
}
