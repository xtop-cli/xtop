use super::support::*;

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
