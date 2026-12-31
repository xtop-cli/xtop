use super::support::*;

#[test]
fn memory_history_chart_paints_heat_colored_braille() {
    // A history sweeping 0 -> 100: cells below 50% of the axis are
    // good-colored, 50..84% warn, >= 85% (the mem alert threshold)
    // alert.
    let mut state = TinyState::empty();
    let mut hist = VecDeque::new();
    for t in 0..21 {
        hist.push_back((t as f64, t as f64 * 5.0));
    }
    state.mem_history = hist;
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("⣿"), "braille glyphs drawn: {text}");
    let buf = term.backend().buffer();
    let mut good = 0;
    let mut warn = 0;
    let mut alert = 0;
    for cell in buf.content() {
        let s = cell.symbol();
        if matches!(s, "⣀" | "⣰" | "⣶" | "⣿") {
            let fg = cell.style().fg.unwrap_or_default();
            if color_eq(fg, [32, 32, 32]) {
                good += 1;
            } else if color_eq(fg, [48, 48, 48]) {
                warn += 1;
            } else if color_eq(fg, [16, 16, 16]) {
                alert += 1;
            }
        }
    }
    assert!(good > 0, "low cells are good-colored");
    assert!(warn > 0, "cells at/over 50% of the axis are warn-colored");
    assert!(
        alert > 0,
        "cells at/over the mem threshold are alert-colored"
    );
}

#[test]
fn ux8_memory_history_chart_grows_with_the_box_height() {
    // A tall memory box must render a tall braille plot: the number of
    // text rows holding braille glyphs grows with the inner height.
    let mut state = TinyState::empty();
    let mut hist = VecDeque::new();
    for t in 0..40 {
        hist.push_back((t as f64, 50.0));
    }
    state.mem_history = hist;
    state.snap.memory = MemoryInfo {
        total: 16 * 1024 * 1024 * 1024,
        used: 8 * 1024 * 1024 * 1024,
        available: 8 * 1024 * 1024 * 1024,
        free: 8 * 1024 * 1024 * 1024,
        percent: 50.0,
    };
    let braille_rows = |h: u16| -> usize {
        let mut term = terminal(60, h);
        draw(&mut term, &state, Rect::new(0, 0, 60, h));
        body_lines(&term).iter().filter(|l| l.contains('⣿')).count()
    };
    let short = braille_rows(7);
    let tall = braille_rows(20);
    assert!(short >= 1, "short box keeps a visible chart");
    assert!(
        tall > short + 3,
        "chart rows grow with the box height: {short} -> {tall}"
    );
}
