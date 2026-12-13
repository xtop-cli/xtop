//! CPU widget entry point and per-core grid composition.

use crate::core::plugin_contract::model::CpuInfo;
use crate::core::render::glyph::{to_color, ChartCharset};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::options::{boolean, core_selection, CpuChart};
use crate::tui::packs::shared::util::{
    draw_frame, format_watts, resolved_charset, truncate_chars, Painter, ROLE_DIM,
};
use ratatui::prelude::*;
use ratatui::Frame;
use serde_json::Value;

use crate::tui::packs::cpu::chart::{average_history, draw_history_area, unified_bar_row};
use crate::tui::packs::cpu::options::{
    TempPref, BAR_MIN_WIDTH, CHART_MIN_WIDTH, MODEL_MAX_CHARS, PCT_WIDTH,
};
use crate::tui::packs::cpu::rows::{draw_grid, fit_extras};

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let Some(snap) = state.snapshot() else {
        return;
    };

    // UX9.5 title: the CPU model name (sanitized/truncated) when the
    // kernel reports one, plus the existing max-temperature suffix.
    let model = state.sys_info().cpu_model;
    let mut title = String::from("CPU");
    if let Some(model) = &model {
        let shown = truncate_chars(model, MODEL_MAX_CHARS);
        title.push_str(&format!(" ({shown})"));
    }
    if snap.cpu_temp > 0.0 {
        if model.is_some() {
            title.push_str(&format!(" — Max {:.0}°C", snap.cpu_temp));
        } else {
            title.push_str(&format!(" (Max: {:.1}°C)", snap.cpu_temp));
        }
    }
    // Long model names must never spill over the frame: the title is cut
    // to the area width with a visible `…` when needed.
    let title = truncate_chars(&title, area.width.saturating_sub(4).max(8) as usize);

    let inner = draw_frame(f, state, "cpu", opts, title, fg, bg, area);
    if snap.cpus.is_empty() || inner.height == 0 || inner.width == 0 {
        return;
    }

    let selection = match opts {
        None => core_selection(&Value::Null, "cores"),
        Some(o) => core_selection(o, "cores"),
    };
    let shown = selection.resolve(&snap.cpus);
    if shown.is_empty() {
        return;
    }
    let show_freq = opts.and_then(|o| boolean(o, "show_freq")).unwrap_or(false);
    let temp_pref = TempPref::from_options(opts);
    let chart_mode = CpuChart::from_options(opts, "chart");
    let charset = resolved_charset(state, "cpu", opts);

    render_body(
        f, state, &shown, inner, show_freq, temp_pref, chart_mode, charset,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_body(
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

    // Frequency/temperature cells appear when asked for and at least one
    // shown core reports the datum (rows stay aligned either way; temps are
    // never fabricated).
    let freq_on = show_freq && shown.iter().any(|c| c.frequency > 0);
    let temps_exist = shown.iter().any(|c| c.temp_c.is_some());
    let temp_on = temp_pref != TempPref::Off && temps_exist;

    // Fixed row prefix: label | percent. Extras right of the percent are the
    // frequency cell, then the gradient bar, then the temperature cell at
    // the column's right end; extras yield to the bar when the column is
    // narrow (temperature first — frequency is the UX2 option).
    let label_w = shown
        .iter()
        .map(|c| format!("CPU{}", c.cpu_id).len() as u16)
        .max()
        .unwrap_or(4);
    let prefix_w = label_w + 1 + PCT_WIDTH + 1;

    // Two columns only when each column keeps its minimum row width (plus a
    // one-column gutter between the columns) — extras are re-fitted to the
    // surviving column width.
    let two_col_w = inner.width.saturating_sub(1) / 2;
    let cols = if prefix_w + BAR_MIN_WIDTH <= two_col_w {
        2
    } else {
        1
    };
    let gutter = cols - 1;
    let col_w = (inner.width - gutter) / cols;
    let (use_freq, use_temp) = if cols == 2 {
        fit_extras(two_col_w, prefix_w, freq_on, temp_on)
    } else {
        fit_extras(col_w, prefix_w, freq_on, temp_on)
    };

    let per_col = count.div_ceil(cols as usize);
    let avail = inner.height as usize;
    // Rows never exceed the area; leftover rows belong to the history.
    let rows_per_col = per_col.min(avail);

    draw_grid(
        f,
        state,
        shown,
        inner,
        rows_per_col,
        cols,
        col_w,
        gutter,
        label_w,
        prefix_w,
        use_freq,
        use_temp,
        charset,
    );

    // --- unified row + history in the leftover rows (UX9.5) ---------------
    //
    // The first leftover row (when at least two remain) is the unified
    // usage+temp+power bar; the rows below it host the history chart (or a
    // compact numeric summary when no chartable history exists).
    let grid_rows = rows_per_col.min(avail);
    let leftover = avail - grid_rows;
    if leftover == 0 {
        return;
    }
    let leftover = leftover as u16;
    let wide_enough = inner.width >= CHART_MIN_WIDTH;

    // The series the chart mode plots, when a chartable history exists.
    let plot: Option<Plot> = match chart_mode {
        CpuChart::Average => {
            let avg = average_history(state);
            (avg.len() >= 2).then_some(Plot::Average(avg))
        }
        CpuChart::PerCore => {
            let mut owned: Vec<(usize, Vec<(f64, f64)>)> = Vec::new();
            for (i, core) in shown.iter().enumerate() {
                let history: Vec<(f64, f64)> = state
                    .cpu_history()
                    .get(core.cpu_id)
                    .map(|h| h.iter().copied().collect())
                    .unwrap_or_default();
                if history.len() >= 2 {
                    owned.push((i, history));
                }
            }
            (!owned.is_empty()).then_some(Plot::PerCore(owned))
        }
    };

    if let Some(plot) = &plot {
        if wide_enough {
            let series: Vec<chart::Series> = match plot {
                Plot::Average(avg) => vec![chart::Series {
                    values: avg,
                    role: None,
                }],
                Plot::PerCore(groups) => groups
                    .iter()
                    .map(|(i, h)| chart::Series {
                        values: h,
                        role: Some(crate::tui::packs::shared::util::series_role(*i)),
                    })
                    .collect(),
            };
            if leftover >= 2 {
                // Unified usage+temp+power row above the history plot.
                let mut painter = Painter::new(f.buffer_mut());
                let unify_y = inner.y + grid_rows as u16;
                unified_bar_row(
                    &mut painter,
                    state,
                    inner,
                    unify_y,
                    machine_avg(state),
                    if temp_on { shown_max_temp(shown) } else { None },
                    state.sys_info().package_power_w,
                );
                draw_history_area(
                    f,
                    state,
                    inner,
                    leftover - 1,
                    charset,
                    &series,
                    state.alerts().cpu_high,
                );
                return;
            }
            // A single leftover row: the classic one-row history (sparkline)
            // keeps the row — the unify row needs two.
            draw_history_area(
                f,
                state,
                inner,
                leftover,
                charset,
                &series,
                state.alerts().cpu_high,
            );
            return;
        }
    }

    // No chartable history (or the area is too narrow): compact numeric
    // summary instead of garbage. A package-power readout trails the line
    // when the kernel reports one (UX9.5 "power line" fallback).
    let avg = machine_avg(state);
    let total = state.snapshot().map(|s| s.cpus.len()).unwrap_or(0);
    let mut line = if shown.len() != total {
        format!("Cores: {}/{}  Avg: {:.0}%", shown.len(), total, avg)
    } else {
        format!("Avg: {:.0}%", avg)
    };
    if let Some(w) = state.sys_info().package_power_w {
        line.push_str(&format!("  Pkg {}W", format_watts(w)));
    }
    let mut painter = Painter::new(f.buffer_mut());
    painter.text(
        inner.x,
        inner.y + grid_rows as u16,
        &line,
        Style::default().fg(to_color(state.theme_palette()[ROLE_DIM])),
    );
}

/// The history plot data of one chart mode (owned, mode-specific).
enum Plot {
    /// One machine-wide average series (heat coloring).
    Average(Vec<(f64, f64)>),
    /// One series per shown core with its ramp role.
    PerCore(Vec<(usize, Vec<(f64, f64)>)>),
}

/// Machine-wide average usage over every snapshot core (0 with none).
fn machine_avg(state: &dyn WidgetState) -> f64 {
    state
        .snapshot()
        .map(|s| {
            if s.cpus.is_empty() {
                0.0
            } else {
                s.cpus.iter().map(|c| c.usage).sum::<f64>() / s.cpus.len() as f64
            }
        })
        .unwrap_or(0.0)
}

/// The maximum temperature over the shown cores that report one.
fn shown_max_temp(shown: &[&CpuInfo]) -> Option<f32> {
    shown
        .iter()
        .filter_map(|c| c.temp_c)
        .fold(None, |acc: Option<f32>, t| {
            Some(match acc {
                None => t,
                Some(a) => a.max(t),
            })
        })
}
