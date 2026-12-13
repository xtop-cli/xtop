use crate::core::plugin_contract::model::CpuInfo;
use crate::core::render::WidgetState;
use crate::tui::packs::cpu::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use serde_json::json;
use std::collections::VecDeque;

fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`cpu` failed to render: {e}"));
}

fn flat_history(cpus: &[CpuInfo], value: f64) -> Vec<VecDeque<(f64, f64)>> {
    cpus.iter()
        .map(|_| (0..10).map(|t| (t as f64, value)).collect())
        .collect()
}

fn row_with<'a>(rows: &'a [String], needle: &str) -> &'a str {
    rows.iter()
        .find(|row| row.contains(needle))
        .map(String::as_str)
        .unwrap_or_else(|| panic!("row containing `{needle}`: {rows:?}"))
}

#[test]
fn cpu_options_every_combination_renders_without_panic() {
    let combos = [
        json!({ "chart": "average" }),
        json!({ "chart": "per-core" }),
        json!({ "cores": "0,2" }),
        json!({ "cores": "1-2" }),
        json!({ "show_freq": true }),
        json!({ "show_temp": false }),
        json!({ "show_temp": true }),
        json!({ "charset": "block" }),
        json!({ "borders": "ascii" }),
    ];
    for opts in combos {
        let state = TinyState::sampled_cpus(4).with_options(opts);
        for (w, h) in [(80, 24), (20, 10)] {
            let mut term = terminal(w, h);
            draw(&mut term, &state, Rect::new(0, 0, w, h));
        }
    }
}

#[test]
fn cpu_rows_are_aligned_label_percent_then_bar() {
    let state = TinyState::sampled_cpus(4);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let row = row_with(&body, "CPU0");
    assert!(row.trim_start().starts_with("CPU0"), "label first: {row}");
    assert!(row.contains("10%"), "percent cell present: {row}");
    let pct_end = row.find("10%").unwrap() + 3;
    assert!(
        row[pct_end..]
            .chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "gradient bar after the percent cell: {row}"
    );
}

#[test]
fn cpu_cores_subset_restricts_the_drawn_rows() {
    let state = TinyState::sampled_cpus(4).with_options(json!({ "cores": "0,2" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("CPU0"), "subset core 0 drawn: {text}");
    assert!(text.contains("CPU2"), "subset core 2 drawn: {text}");
    assert!(!text.contains("CPU1"), "core 1 hidden by subset");
    assert!(!text.contains("CPU3"), "core 3 hidden by subset");
}

#[test]
fn cpu_range_subset_parses_and_draws() {
    let state = TinyState::sampled_cpus(4).with_options(json!({ "cores": "1-2" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("CPU1"), "range core 1 drawn: {text}");
    assert!(text.contains("CPU2"), "range core 2 drawn: {text}");
    assert!(!text.contains("CPU0"), "core 0 outside the range");
    assert!(!text.contains("CPU3"), "core 3 outside the range");
}

#[test]
fn cpu_all_cores_default_grid_with_chart() {
    let state = TinyState::sampled_cpus(4);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    for id in 0..4 {
        assert!(text.contains(&format!("CPU{id}")), "core {id} listed");
    }
    assert!(
        text.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "average chart braille drawn: {text}"
    );
}

#[test]
fn cpu_show_freq_appends_ghz_when_frequency_present() {
    let state = TinyState::sampled_cpus(2).with_options(json!({ "show_freq": true }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("2.40GHz"), "core 0 frequency: {text}");
    assert!(text.contains("2.60GHz"), "core 1 frequency: {text}");
}

#[test]
fn cpu_show_freq_skips_ghz_when_all_frequencies_zero() {
    let mut state = TinyState::sampled_cpus(2);
    let mut cpus = state.snap.cpus.clone();
    for c in &mut cpus {
        c.frequency = 0;
    }
    state.set_cpus(cpus);
    let state = state.with_options(json!({ "show_freq": true }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(!text.contains("GHz"), "no frequency to show: {text}");
    assert!(text.contains("CPU0"), "core rows still drawn");
}

#[test]
fn cpu_narrow_boxes_fall_back_to_a_numeric_summary() {
    let state = TinyState::sampled_cpus(4);
    let mut term = terminal(10, 8);
    draw(&mut term, &state, Rect::new(0, 0, 10, 8));
    let text = all_text(&term);
    assert!(
        text.contains("Avg:"),
        "numeric summary instead of a chart: {text}"
    );
    for row in lines(&term) {
        assert!(
            row.chars().count() <= 10,
            "row inside the terminal: {row:?}"
        );
    }
}

#[test]
fn cpu_average_chart_is_a_flat_braille_band_at_fifty_percent() {
    let mut state = TinyState::empty();
    let cpus: Vec<CpuInfo> = (0..4).map(|i| cpu(i, 50.0, 3_000)).collect();
    state.set_cpus(cpus);
    state.cpu_history = flat_history(&state.snap.cpus, 50.0);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let full = all_text(&term).chars().filter(|&c| c == '⣿').count();
    assert!(
        full >= 8,
        "flat 50% fills at least 8 full braille rows, saw {full}"
    );
    let braille_rows = body_lines(&term)
        .iter()
        .filter(|l| l.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')))
        .count();
    assert!(
        braille_rows >= 2,
        "no cramped one-line braille: {braille_rows}"
    );
}

#[test]
fn cpu_per_core_chart_colors_columns_with_the_leading_series() {
    let mut state = TinyState::empty();
    let cpus: Vec<CpuInfo> = (0..2).map(|i| cpu(i, 50.0, 3_000)).collect();
    state.set_cpus(cpus);
    let lead_a: VecDeque<(f64, f64)> = (0..12)
        .map(|t| (t as f64, if t % 2 == 0 { 10.0 } else { 90.0 }))
        .collect();
    let lead_b: VecDeque<(f64, f64)> = (0..12)
        .map(|t| (t as f64, if t % 2 == 0 { 90.0 } else { 10.0 }))
        .collect();
    state.cpu_history = vec![lead_a, lead_b];
    let state = state.with_options(json!({ "chart": "per-core" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let buf = term.backend().buffer();
    let mut first = 0;
    let mut second = 0;
    for cell in buf.content() {
        if matches!(cell.symbol(), "⣀" | "⣰" | "⣶" | "⣿") {
            if color_eq(cell.style().fg.unwrap_or_default(), [144, 144, 144]) {
                first += 1;
            }
            if color_eq(cell.style().fg.unwrap_or_default(), [160, 160, 160]) {
                second += 1;
            }
        }
    }
    assert!(
        first > 0 && second > 0,
        "each core series paints cells when it leads the envelope: {first}/{second}"
    );
}

#[test]
fn sparkline_replaces_single_row_braille_with_block_ramp() {
    let state = TinyState::sampled_cpus(2);
    let mut term = terminal(80, 4);
    draw(&mut term, &state, Rect::new(0, 0, 80, 4));
    let text = all_text(&term);
    assert!(
        text.chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "sparkline draws block ramp: {text}"
    );
    assert!(!text.contains('⣿'), "no cramped one-line braille: {text}");
}

#[test]
fn ux8_cpu_temps_show_by_default_when_present_and_color_by_ramp() {
    let state = TinyState::sampled_temps(4);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("35°"), "cool core temp drawn: {text}");
    assert!(text.contains("38°"), "warm core temp drawn: {text}");
    let buf = term.backend().buffer();
    assert!(
        buf.content()
            .iter()
            .any(|cell| color_eq(cell.style().fg.unwrap_or_default(), [32, 32, 32])),
        "cool temp uses the good ramp role"
    );
}

#[test]
fn ux8_cpu_temps_hide_on_show_temp_false_and_never_fabricate() {
    let state = TinyState::sampled_temps(4).with_options(json!({ "show_temp": false }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    assert!(!all_text(&term).contains('°'), "no temp cells when off");

    let cold = TinyState::sampled().with_options(json!({ "show_temp": true }));
    let mut term2 = terminal(80, 24);
    draw(&mut term2, &cold, Rect::new(0, 0, 80, 24));
    assert!(!all_text(&term2).contains('°'), "no fake temp without data");
}

#[test]
fn ux8_cpu_temp_cell_aligns_with_frequency_on_wide_rows() {
    let state = TinyState::sampled_temps(2).with_options(json!({ "show_freq": true }));
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let body = body_lines(&term);
    let row = row_with(&body, "CPU0");
    assert!(
        row.contains("2.40GHz"),
        "freq cells drawn with temps: {row}"
    );
    assert!(row.contains("35°"), "temp degrees: {row}");
}

#[test]
fn ux9_title_carries_the_cpu_model_and_the_max_temp() {
    let mut state = TinyState::sampled_cpus(2);
    state.set_cpu_model(Some("AMD Ryzen 7 5800X"));
    state.snap.cpu_temp = 63.0;
    let mut term = terminal(100, 12);
    draw(&mut term, &state, Rect::new(0, 0, 100, 12));
    let text = all_text(&term);
    assert!(
        text.contains("AMD Ryzen 7 5800X"),
        "model title present: {text}"
    );
    assert!(text.contains("Max 63°C"), "max temp: {text}");

    let mut plain = TinyState::sampled_cpus(2);
    plain.set_cpu_model(Some("AMD Ryzen 7 5800X"));
    let mut term2 = terminal(100, 12);
    draw(&mut term2, &plain, Rect::new(0, 0, 100, 12));
    let text2 = all_text(&term2);
    assert!(
        text2.contains("AMD Ryzen 7 5800X"),
        "model without max: {text2}"
    );
    assert!(!text2.contains("Max"), "no fabricated max suffix");
}

#[test]
fn ux9_title_long_models_are_truncated_with_ellipsis() {
    let mut state = TinyState::sampled_cpus(2);
    let long = "AMD Ryzen 9 9950X3D 16-Core Processor with a very long marketing name";
    state.set_cpu_model(Some(long));
    let mut term = terminal(60, 10);
    draw(&mut term, &state, Rect::new(0, 0, 60, 10));
    let text = all_text(&term);
    assert!(text.contains('…'), "title cut with an ellipsis: {text}");
    for row in lines(&term) {
        assert!(row.chars().count() <= 60, "title never overflows: {row:?}");
    }
}

#[test]
fn ux9_per_core_heat_marks_paint_braille_and_honor_show_temp() {
    let state = TinyState::sampled_temps(4);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let marks: usize = body
        .iter()
        .filter(|l| l.contains("CPU"))
        .map(|row| {
            row.chars()
                .filter(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿'))
                .count()
        })
        .sum();
    assert_eq!(marks, 4, "one heat mark per core row: {body:?}");

    let off = TinyState::sampled_temps(4).with_options(json!({ "show_temp": false }));
    let mut term2 = terminal(80, 24);
    draw(&mut term2, &off, Rect::new(0, 0, 80, 24));
    let body2 = body_lines(&term2);
    assert!(
        body2
            .iter()
            .filter(|l| l.contains("CPU"))
            .all(|row| !row.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿'))),
        "no heat braille on the core rows when temps are off"
    );
}

#[test]
fn ux9_unified_bar_shows_usage_temp_power_segments() {
    let mut state = TinyState::sampled_temps(4);
    state.set_package_power(Some(38.4));
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let text = all_text(&term);
    assert!(text.contains("usage"), "usage token: {text}");
    assert!(text.contains("temp"), "temp token: {text}");
    assert!(text.contains("power"), "power token: {text}");
    assert!(text.contains("38.4W"), "power value in watts: {text}");
    assert!(
        text.chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "colored share portions drawn: {text}"
    );
}

#[test]
fn ux9_unified_bar_omits_missing_segments_and_keeps_power_in_the_fallback() {
    // Temps present, power absent: no power token anywhere.
    let state = TinyState::sampled_temps(4);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    assert!(
        !all_text(&term).contains("power"),
        "no fabricated power segment"
    );

    // No chartable history (empty histories): the compact summary keeps a
    // real package-power readout.
    let mut state = TinyState::empty();
    state.set_cpus(vec![cpu(0, 42.0, 3_000), cpu(1, 50.0, 3_000)]);
    state.cpu_history.clear();
    state.set_package_power(Some(38.4));
    let mut term2 = terminal(80, 12);
    draw(&mut term2, &state, Rect::new(0, 0, 80, 12));
    let text = all_text(&term2);
    assert!(text.contains("Pkg 38.4W"), "package power line: {text}");
}

#[test]
fn ux9_unified_bar_narrow_boxes_never_overflow() {
    let mut state = TinyState::sampled_temps(4);
    state.set_package_power(Some(38.4));
    for (w, h) in [(30, 10), (20, 10)] {
        let mut term = terminal(w, h);
        draw(&mut term, &state, Rect::new(0, 0, w, h));
        for row in lines(&term) {
            assert!(
                row.chars().count() <= w as usize,
                "row inside the terminal at {w}x{h}: {row:?}"
            );
        }
    }
}

#[test]
fn ux9_cpu_history_row_carries_its_in_box_label() {
    let state = TinyState::sampled_cpus(4);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    assert!(
        all_text(&term).contains("history: cpu %"),
        "history area self-describes"
    );
}
