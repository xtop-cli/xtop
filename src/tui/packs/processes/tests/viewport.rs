use super::support::*;

#[test]
fn processes_window_start_keeps_selection_visible() {
    assert_eq!(window_start(0, 200, 20), 0);
    assert_eq!(window_start(3, 200, 20), 0);
    assert_eq!(window_start(100, 200, 20), 90);
    assert_eq!(window_start(50, 200, 20), 40);
    assert_eq!(window_start(199, 200, 20), 180);
    assert_eq!(window_start(195, 200, 20), 180);
    assert_eq!(window_start(7, 10, 20), 0);
    assert_eq!(window_start(0, 0, 20), 0);
}

#[test]
fn processes_viewport_scrolls_through_the_full_list() {
    // 60 processes, a 30-row box: the window must center on the selected
    // item, far enough down that the first process is not visible.
    let mut state = TinyState::empty();
    let procs: Vec<ProcessInfo> = (0..60).map(|i| process(i as u32, 1.0)).collect();
    state.set_processes(procs);
    let selected = state.processes.last().unwrap().pid;
    let state = state.with_selected(selected);
    let mut term = terminal(80, 30);
    draw(&mut term, &state, Rect::new(0, 0, 80, 30));
    let text = all_text(&term);
    assert!(text.contains("proc-59"), "selected item visible: {text}");
    assert!(!text.contains("proc-0"), "window scrolled past the head");
    assert!(
        text.contains("proc-46"),
        "top of the window keeps ~half a screen of context"
    );
    // A scrollbar thumb appears at the right edge of the inner rows.
    let thumb = body_lines(&term).iter().any(|l| l.ends_with('█'));
    assert!(thumb, "scrollbar thumb drawn when windowed");
}
