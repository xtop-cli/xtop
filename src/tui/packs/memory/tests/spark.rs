use super::support::*;

#[test]
fn ux9_free_share_spark_trails_the_ram_row_when_width_allows() {
    // History + wide row: braille spark of the FREE share (derived from
    // the used-percent history: 100 - used), colored by headroom.
    let mut state = TinyState::sampled();
    state.set_mem_history(&[10.0, 25.0, 40.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let body = body_lines(&term);
    let ram = body.iter().find(|l| l.starts_with("RAM")).unwrap().clone();
    // Free shares 90/75/60 -> braille cells ⣿ ⣶ ⣰ (high free = tall).
    assert!(
        ram.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "free braille spark on the RAM row: {ram}"
    );
    assert!(
        ram.contains("⣿") && ram.contains("⣰"),
        "spark glyph heights follow the free share: {ram}"
    );
    // The spark cells take the good role while headroom is plentiful.
    let buf = term.backend().buffer();
    let mut good_cells = 0;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.starts_with("│RAM") {
            for (x, ch) in line.chars().enumerate() {
                if matches!(ch, '⣀' | '⣰' | '⣶' | '⣿') {
                    let cell = buf.cell((x as u16, y as u16)).unwrap();
                    if color_eq(cell.style().fg.unwrap_or_default(), [32, 32, 32]) {
                        good_cells += 1;
                    }
                }
            }
        }
    }
    assert!(good_cells >= 2, "free spark colored in the good role");
}

#[test]
fn ux9_free_spark_turns_alert_when_the_machine_cramps() {
    // Used history near the threshold: free share tiny -> the spark
    // glyphs paint the alert role (scarcity), never green.
    let mut state = TinyState::sampled();
    state.set_mem_history(&[88.0, 91.0, 95.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let buf = term.backend().buffer();
    let mut alert_cells = 0;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.starts_with("│RAM") {
            for (x, ch) in line.chars().enumerate() {
                if matches!(ch, '⣀' | '⣰' | '⣶' | '⣿') {
                    let cell = buf.cell((x as u16, y as u16)).unwrap();
                    if color_eq(cell.style().fg.unwrap_or_default(), [16, 16, 16]) {
                        alert_cells += 1;
                    }
                }
            }
        }
    }
    assert!(alert_cells >= 2, "cramped memory paints alert spark cells");
}

#[test]
fn ux9_free_spark_absent_without_history_or_on_narrow_rows() {
    // No memory history: no spark glyphs, the detail keeps showing.
    let mut state = TinyState::empty();
    state.snap.memory = MemoryInfo {
        total: 16 * 1024 * 1024 * 1024,
        used: 8 * 1024 * 1024 * 1024,
        available: 8 * 1024 * 1024 * 1024,
        free: 7 * 1024 * 1024 * 1024,
        percent: 50.0,
    };
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let body = body_lines(&term);
    let ram = body.iter().find(|l| l.starts_with("RAM")).unwrap().clone();
    assert!(ram.contains("free 7.0 GB"), "amounts still shown: {ram}");
    assert!(
        !ram.contains('⣿') && !ram.contains('⣰') && !ram.contains('⣶') && !ram.contains('⣀'),
        "no fabricated spark without a history: {ram}"
    );

    // Narrow row: bar only, no detail, no spark (never wraps).
    let mut state2 = TinyState::sampled();
    state2.set_mem_history(&[50.0, 60.0]);
    let mut term2 = terminal(30, 8);
    draw(&mut term2, &state2, Rect::new(0, 0, 30, 8));
    for l in body_lines(&term2) {
        assert!(l.chars().count() <= 28, "single logical line: {l}");
    }
}
