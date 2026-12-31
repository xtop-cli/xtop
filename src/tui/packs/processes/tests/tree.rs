use super::support::*;

#[test]
fn processes_tree_renders_parent_child_connectors() {
    let mut state = TinyState::sampled().with_options(json!({ "tree": true }));
    let parent = process(10, 30.0);
    let mut child = process(11, 10.0);
    child.parent_pid = Some(10);
    let mut grandchild = process(12, 5.0);
    grandchild.parent_pid = Some(11);
    state.set_processes(vec![parent, child, grandchild]);

    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("proc-10"), "parent row: {text}");
    assert!(
        text.contains("\u{2514}\u{2500} proc-11"),
        "child connector: {text}"
    );
    assert!(
        text.contains("   \u{2514}\u{2500} proc-"),
        "grandchild indentation: {text}"
    );
}
