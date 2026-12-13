//! The five summary content rows.

use crate::core::plugin_contract::model::{ProcessInfo, SystemSnapshot};
use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::processes::state_buckets;
use crate::tui::packs::shared::util::{
    block_bar, format_uptime, gauge_gradient, truncate_chars, Painter, ROLE_ALERT, ROLE_DIM,
    ROLE_FG, ROLE_GOOD,
};
use ratatui::prelude::*;

use crate::tui::packs::summary::render::PCT_WIDTH;

/// The machine-average CPU usage over the snapshot's cores (0 with none).
pub(crate) fn cpu_avg(snap: &SystemSnapshot) -> f64 {
    if snap.cpus.is_empty() {
        0.0
    } else {
        snap.cpus.iter().map(|c| c.usage).sum::<f64>() / snap.cpus.len() as f64
    }
}

/// The load-average content row: `Load` label, then the three values
/// colored by their share of the logical cores. Single line; the trailing
/// area is left for the inline sparkline.
#[allow(clippy::too_many_arguments)]
pub(crate) fn load_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    one: f64,
    five: f64,
    fifteen: f64,
    cores: f64,
) -> u16 {
    painter.text(
        inner.x,
        y,
        "Load",
        Style::default()
            .fg(to_color(state.theme_palette()[ROLE_FG]))
            .add_modifier(Modifier::BOLD),
    );
    let mut x = inner.x + 5;
    for (i, val) in [one, five, fifteen].iter().enumerate() {
        if i > 0 {
            painter.put(x, y, ' ', Style::default());
            x += 1;
        }
        let pct = val / cores * 100.0;
        let role = gauge_gradient(pct, state.alerts().cpu_high);
        let text = format!("{val:.2}");
        let room = (inner.x + inner.width).saturating_sub(x);
        if room > 0 {
            let text = truncate_chars(&text, room as usize);
            painter.text(
                x,
                y,
                &text,
                Style::default()
                    .fg(to_color(state.theme_palette()[role]))
                    .add_modifier(Modifier::BOLD),
            );
            x += text.len() as u16;
        }
    }
    y + 1
}

/// One gauge content row: bold label, right-aligned percent cell, gradient
/// bar to the row end (or up to a right-aligned detail/tail when the bar
/// keeps at least six cells).
#[allow(clippy::too_many_arguments)]
pub(crate) fn gauge_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    label: &str,
    pct: f64,
    detail: Option<&str>,
    alert_at: f64,
    tail: Option<&str>,
) -> u16 {
    let palette = state.theme_palette();
    let role = if pct > alert_at {
        ROLE_ALERT
    } else {
        gauge_gradient(pct, alert_at)
    };
    let color = to_color(palette[role]);
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);

    painter.text(
        inner.x,
        y,
        label,
        Style::default().fg(fg_color).add_modifier(Modifier::BOLD),
    );
    let pct_text = format!("{:.0}%", pct);
    let x_pct = inner.x + label.len() as u16 + 1 + PCT_WIDTH.saturating_sub(pct_text.len() as u16);
    painter.text(
        x_pct,
        y,
        &pct_text,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    );

    let bar_x = inner.x + label.len() as u16 + 1 + PCT_WIDTH + 1;
    let mut end = inner.x + inner.width;
    // Right-aligned detail (dim) or tail (fg) when the bar keeps 6 cells.
    let show_detail = detail.is_some_and(|d| {
        let w = d.len() as u16;
        w > 0 && bar_x + 6 + 1 + w <= end
    });
    let show_tail = !show_detail
        && tail.is_some_and(|t| {
            let w = t.len() as u16;
            w > 0 && bar_x + 6 + 1 + w <= end
        });
    if show_detail {
        let text = detail.unwrap_or("");
        let w = text.len() as u16;
        painter.text(
            end - w,
            y,
            &truncate_chars(text, w as usize),
            Style::default().fg(dim),
        );
        end = end.saturating_sub(w + 1);
    } else if show_tail {
        let text = tail.unwrap_or("");
        let w = text.len() as u16;
        painter.text(
            end - w,
            y,
            &truncate_chars(text, w as usize),
            Style::default().fg(fg_color),
        );
        end = end.saturating_sub(w + 1);
    }
    let bar_w = end.saturating_sub(bar_x);
    if bar_w > 0 && pct > 0.0 {
        block_bar(
            painter,
            bar_x,
            y,
            bar_w,
            pct.clamp(0.0, 100.0),
            Style::default().fg(color),
        );
    }
    y + 1
}

/// The process-count row: `Procs {total}` plus per-state counts when the
/// snapshot's process states are usable. Bucket labels are dim; the counts
/// take role colors (Run good, Sleep fg, Zombie alert, Idle/Stop/Other
/// dim). Single line, truncated — never wrapped.
pub(crate) fn procs_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    processes: &[ProcessInfo],
) -> u16 {
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);
    let good = to_color(palette[ROLE_GOOD]);
    let alert = to_color(palette[ROLE_ALERT]);

    let buckets = state_buckets(processes);
    let segments: Vec<(String, Style)> = {
        let mut segs: Vec<(String, Style)> = vec![(
            format!("Procs {}", processes.len()),
            Style::default().fg(fg_color).add_modifier(Modifier::BOLD),
        )];
        for (label, count) in &buckets {
            if *count == 0 {
                continue;
            }
            let role_color = match *label {
                "Run" => good,
                "Sleep" => fg_color,
                "Zombie" => alert,
                _ => dim,
            };
            // ` Run 2` — the count takes its own role color.
            segs.push((format!(" {label} "), Style::default().fg(dim)));
            segs.push((
                count.to_string(),
                Style::default().fg(role_color).add_modifier(Modifier::BOLD),
            ));
        }
        segs
    };
    let mut x = inner.x;
    for (text, style) in segments {
        let room = (inner.x + inner.width).saturating_sub(x);
        if room == 0 {
            break;
        }
        let text = truncate_chars(&text, room as usize);
        painter.text(x, y, &text, style);
        x += text.len() as u16;
    }
    y + 1
}

/// The uptime content row (`Uptime 0d 7h 27m 9s`, dim label + fg value).
pub(crate) fn uptime_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    uptime: u64,
) -> u16 {
    let dim = to_color(state.theme_palette()[ROLE_DIM]);
    let fg_color = to_color(state.theme_palette()[ROLE_FG]);
    let full = format!("Uptime {}", format_uptime(uptime));
    let text = truncate_chars(&full, inner.width as usize);
    let (label, value) = match text.split_once(' ') {
        Some((l, v)) if l == "Uptime" => (l, v),
        _ => ("", text.as_str()),
    };
    painter.text(inner.x, y, label, Style::default().fg(dim));
    if !value.is_empty() {
        painter.text(
            inner.x + label.len() as u16 + 1,
            y,
            value,
            Style::default().fg(fg_color),
        );
    }
    y + 1
}
