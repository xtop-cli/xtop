use super::support::*;

#[test]
fn format_total_cpu_boundary_rules() {
    assert_eq!(format_total_cpu(0.7), "0.7");
    assert_eq!(format_total_cpu(9.99), "10.0");
    assert_eq!(format_total_cpu(9.4), "9.4");
    assert_eq!(format_total_cpu(10.0), "10");
    assert_eq!(format_total_cpu(34.0), "34");
    assert_eq!(format_total_cpu(100.0), "100");
    assert_eq!(format_total_cpu(0.0), "0.0");
}

#[test]
fn processes_total_basis_formats_as_machine_share() {
    let state = TinyState::sampled()
        .with_cores(24)
        .with_options(json!({ "cpu": "total" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("0.5"), "total cell: {row}");
    assert!(!row.contains("12.5%"), "total basis hides the raw value");
}

#[test]
fn processes_both_bases_show_two_columns() {
    let state = TinyState::sampled()
        .with_cores(24)
        .with_options(json!({ "cpu": "both" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("12.5%"), "core cell in row: {row}");
    assert!(row.contains("0.5"), "total cell in row: {row}");
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID") && l.contains("Name"))
        .cloned()
        .unwrap_or_default();
    assert!(header.contains("CPU"), "core header present: {header}");
    assert!(header.contains("CPU%"), "total header present: {header}");
}

#[test]
fn processes_core_basis_is_the_default() {
    let state = TinyState::sampled().with_cores(24);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("12.5%"), "core cell by default: {row}");
    assert!(!row.contains("0.5"), "no total cell without `both`: {row}");
}
