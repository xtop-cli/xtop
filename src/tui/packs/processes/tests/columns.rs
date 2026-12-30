use super::support::*;

#[test]
fn processes_name_column_is_always_present_when_it_fits() {
    // The regression the UX7 visual audit found: at the default layout
    // width the Name column must not be dropped.
    let state = TinyState::sampled();
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID") && l.contains("Name"))
        .cloned()
        .unwrap_or_default();
    assert!(header.contains("Name"), "header keeps Name: {header}");
    assert!(
        all_text(&term).contains("proc-1"),
        "name cell drawn for the process"
    );
}

#[test]
fn processes_narrow_boxes_show_pid_and_cpu_only() {
    let state = TinyState::sampled();
    let mut term = terminal(20, 10);
    draw(&mut term, &state, Rect::new(0, 0, 20, 10));
    let body = body_lines(&term).join("\n");
    // Name does not fit below the fixed minimum; PID and CPU% remain.
    assert!(!body.contains("Name"), "no name column header");
    assert!(!body.contains("User"), "no user column header");
    assert!(body.contains("12.5%"), "cpu cell drawn: {body}");
    assert!(body.contains('│'), "pid column separated");
}

#[test]
fn processes_columns_toggles_hide_mem_and_user() {
    let state =
        TinyState::sampled().with_options(json!({ "columns": { "memory": false, "user": false } }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("proc-1"));
    assert!(!text.contains("64.00 MB"), "memory column hidden");
    assert!(!text.contains("1000"), "user column hidden");
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    assert!(
        !header.contains("Mem") && !header.contains("User"),
        "headers dropped: {header}"
    );
}

#[test]
fn ux9_header_lists_all_columns_and_the_spark_caption() {
    let state = TinyState::sampled();
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    for label in ["PID", "Name", "cpu", "CPU%", "Mem", "User", "Command"] {
        assert!(header.contains(label), "header label {label}: {header}");
    }
}
