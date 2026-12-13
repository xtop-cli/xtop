use crate::core::render::WidgetState;
use crate::tui::packs::sensors::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`sensors` failed to render: {e}"));
}

#[test]
fn ux8_sensors_lists_per_core_temps_with_ramp_colors() {
    let state = TinyState::sampled_temps(8);
    let mut term = terminal(60, 12);
    draw(&mut term, &state, Rect::new(0, 0, 60, 12));
    let text = all_text(&term);
    for id in 0..8 {
        assert!(
            text.contains(&format!("CPU{id}")),
            "core {id} listed: {text}"
        );
        let temp = 35.0 + id as f32 * 2.5;
        assert!(
            text.contains(&format!("{temp:.0}°")),
            "temp {temp:.0}° for core {id}: {text}"
        );
    }
    // Max temperature on the title from the per-core data.
    assert!(
        text.contains("Max: 52.5°C") || text.contains("Max: 53°C"),
        "title max from core temps: {text}"
    );
    // The load-average history chart fills leftover rows (dense).
    let mut state2 = TinyState::sampled_temps(8).with_load_history();
    state2.snap.cpus.truncate(2);
    let mut term2 = terminal(60, 12);
    draw(&mut term2, &state2, Rect::new(0, 0, 60, 12));
    assert!(
        all_text(&term2).contains('⣿'),
        "load chart fills the leftover rows"
    );
}

#[test]
fn ux8_sensors_no_temps_renders_the_honest_line_and_loads() {
    // temp_c None everywhere (macOS/Windows): one honest line + load
    // averages; the box is never empty.
    let state = TinyState::sampled().with_load_history();
    let mut term = terminal(60, 8);
    draw(&mut term, &state, Rect::new(0, 0, 60, 8));
    let text = all_text(&term);
    assert!(
        text.contains("no temperature data"),
        "honest empty-state line: {text}"
    );
    assert!(text.contains("Load"), "load averages shown: {text}");
    assert!(
        !text.contains('°'),
        "no fabricated temperatures anywhere: {text}"
    );

    // An even taller sensors box with no temps fills with the load
    // history chart.
    let mut term2 = terminal(60, 16);
    draw(&mut term2, &state, Rect::new(0, 0, 60, 16));
    assert!(
        all_text(&term2).contains('⣿'),
        "empty sensors box still fills (load chart)"
    );
}

#[test]
fn ux8_sensors_tiny_areas_do_not_panic() {
    for (w, h) in [(40, 15), (20, 10), (12, 6), (10, 4)] {
        let state = TinyState::sampled_temps(16);
        let mut term = terminal(w, h);
        draw(&mut term, &state, Rect::new(0, 0, w, h));
        for row in lines(&term) {
            assert!(
                row.chars().count() <= w as usize,
                "no overflow at {w}x{h}: {row:?}"
            );
        }
    }
}
