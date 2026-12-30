use super::support::*;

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
