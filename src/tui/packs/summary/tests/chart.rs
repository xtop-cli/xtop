use super::support::*;

#[test]
fn ux8_summary_fills_content_and_load_history_chart() {
    // Densely populated: 5 content rows + load chart below at height 12
    // (inner ~10 rows).
    let mut state = TinyState::sampled().with_load_history();
    state.snap.uptime = 3600 * 24 + 3600 * 5 + 60 * 7 + 9;
    state.snap.load_avg = xtop_addon_api::model::LoadAvg {
        one: 2.5,
        five: 2.0,
        fifteen: 1.5,
    };
    let mut term = terminal(60, 12);
    draw(&mut term, &state, Rect::new(0, 0, 60, 12));
    let text = all_text(&term);
    assert!(text.contains("Load"), "load line: {text}");
    assert!(text.contains("2.50"), "load values: {text}");
    assert!(text.contains("CPU"), "cpu gauge: {text}");
    assert!(text.contains("Mem"), "mem gauge: {text}");
    assert!(text.contains("Procs"), "process line: {text}");
    assert!(text.contains("Uptime"), "uptime line: {text}");
    assert!(text.contains("1d 5h 7m 9s"), "uptime value: {text}");
    // Leftover rows carry the load chart (braille across several text
    // rows at the bottom of the box).
    let body = body_lines(&term);
    let braille_rows = body
        .iter()
        .filter(|l| l.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')))
        .count();
    assert!(braille_rows >= 2, "multi-row load chart: {body:?}");
}

#[test]
fn ux8_summary_small_heights_drop_content_and_use_sparkline() {
    // Tiny boxes (terminal 60x4 => inner 2): only the top content rows
    // fit; nothing wraps and nothing panics.
    let state = TinyState::sampled().with_load_history();
    let mut term = terminal(60, 4);
    draw(&mut term, &state, Rect::new(0, 0, 60, 4));
    let text = all_text(&term);
    for row in lines(&term) {
        assert!(row.chars().count() <= 60, "no wrap: {row:?}");
    }
    assert!(text.contains("Load"), "load row kept at h=4");

    // Height 6 (inner 4): Load, CPU, Mem, Procs rows all present.
    let mut term6 = terminal(60, 6);
    draw(&mut term6, &state, Rect::new(0, 0, 60, 6));
    let text6 = all_text(&term6);
    assert!(text6.contains("CPU"), "cpu row at inner 4: {text6}");
    assert!(text6.contains("Mem"), "mem row at inner 4: {text6}");
    assert!(text6.contains("Procs"), "procs row at inner 4: {text6}");

    // Height 8 (inner 6): one leftover row after the 5 content rows —
    // too little for the 2-row chart, so the load row carries the
    // inline block-ramp sparkline instead.
    let mut term8 = terminal(60, 8);
    draw(&mut term8, &state, Rect::new(0, 0, 60, 8));
    let text8 = all_text(&term8);
    assert!(
        text8
            .chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "inline sparkline on the load row: {text8}"
    );
}
