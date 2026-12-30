use super::support::*;

#[test]
fn ux8_summary_process_states_count_buckets() {
    let mut state = TinyState::empty();
    let mut running = process(1, 1.0);
    running.state = "Run".into();
    let mut sleeping = process(2, 1.0);
    sleeping.state = "Sleep".into();
    let mut zombie = process(3, 0.0);
    zombie.state = "Zombie".into();
    let mut weird = process(4, 0.0);
    weird.state = "DiskSleep".into();
    state.set_processes(vec![running, sleeping, zombie, weird]);
    let mut term = terminal(60, 8);
    draw(&mut term, &state, Rect::new(0, 0, 60, 8));
    let text = all_text(&term);
    assert!(text.contains("Procs 4"), "total: {text}");
    assert!(text.contains("Run 1"), "running count: {text}");
    assert!(text.contains("Sleep 2"), "sleeping buckets: {text}");
    assert!(text.contains("Zombie 1"), "zombie count: {text}");
    // Unusable (empty) states degrade to the plain total.
    let mut empty_states = TinyState::empty();
    let mut p = process(1, 1.0);
    p.state = String::new();
    empty_states.set_processes(vec![p]);
    let mut term2 = terminal(60, 8);
    draw(&mut term2, &empty_states, Rect::new(0, 0, 60, 8));
    let text2 = all_text(&term2);
    assert!(text2.contains("Procs 1"), "plain total: {text2}");
    assert!(!text2.contains("Run 0"), "no zero buckets: {text2}");
}
