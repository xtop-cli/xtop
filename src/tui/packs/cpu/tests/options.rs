use super::support::*;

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
