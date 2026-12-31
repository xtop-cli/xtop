use super::support::*;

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
fn ux9_cpu_history_row_carries_its_in_box_label() {
    let state = TinyState::sampled_cpus(4);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    assert!(
        all_text(&term).contains("history: cpu %"),
        "history area self-describes"
    );
}
