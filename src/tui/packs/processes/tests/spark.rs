use super::support::*;

#[test]
fn ux9_cpu_spark_column_paints_braille_history_and_placeholder() {
    // History present: braille spark glyphs in the row.
    let state = TinyState::sampled().with_proc_cpu(1, &[5.0, 30.0, 80.0, 20.0, 95.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "spark glyphs in the row: {row}"
    );
    // The glyph colors follow the heat ramp: the 95% bucket is alert.
    let buf = term.backend().buffer();
    let mut alert_cells = 0;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.contains("proc-1") {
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
    assert!(alert_cells > 0, "hot samples paint the alert role");

    // No history for a pid: the dim `·` placeholder stands in.
    let empty = TinyState::sampled();
    let mut term2 = terminal(100, 24);
    draw(&mut term2, &empty, Rect::new(0, 0, 100, 24));
    let row2 = lines(&term2)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row2.contains('·'), "placeholder on empty history: {row2}");
    assert!(
        !row2.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "no fabricated spark: {row2}"
    );
}

#[test]
fn ux9_cpu_spark_respects_block_charset_option() {
    let state = TinyState::sampled()
        .with_options(json!({ "charset": "block" }))
        .with_proc_cpu(1, &[10.0, 50.0, 90.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "block ramp spark under the block charset: {row}"
    );
    assert!(
        !row.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "no braille glyphs under the block charset"
    );
}
