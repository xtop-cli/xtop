use super::support::*;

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
