use super::support::*;

#[test]
fn ux9_title_carries_the_cpu_model_and_the_max_temp() {
    let mut state = TinyState::sampled_cpus(2);
    state.set_cpu_model(Some("AMD Ryzen 7 5800X"));
    state.snap.cpu_temp = 63.0;
    let mut term = terminal(100, 12);
    draw(&mut term, &state, Rect::new(0, 0, 100, 12));
    let text = all_text(&term);
    assert!(
        text.contains("AMD Ryzen 7 5800X"),
        "model title present: {text}"
    );
    assert!(text.contains("Max 63°C"), "max temp: {text}");

    let mut plain = TinyState::sampled_cpus(2);
    plain.set_cpu_model(Some("AMD Ryzen 7 5800X"));
    let mut term2 = terminal(100, 12);
    draw(&mut term2, &plain, Rect::new(0, 0, 100, 12));
    let text2 = all_text(&term2);
    assert!(
        text2.contains("AMD Ryzen 7 5800X"),
        "model without max: {text2}"
    );
    assert!(!text2.contains("Max"), "no fabricated max suffix");
}

#[test]
fn ux9_title_long_models_are_truncated_with_ellipsis() {
    let mut state = TinyState::sampled_cpus(2);
    let long = "AMD Ryzen 9 9950X3D 16-Core Processor with a very long marketing name";
    state.set_cpu_model(Some(long));
    let mut term = terminal(60, 10);
    draw(&mut term, &state, Rect::new(0, 0, 60, 10));
    let text = all_text(&term);
    assert!(text.contains('…'), "title cut with an ellipsis: {text}");
    for row in lines(&term) {
        assert!(row.chars().count() <= 60, "title never overflows: {row:?}");
    }
}
