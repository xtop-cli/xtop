use super::support::{draw, TestState};

#[test]
fn minimum_size_shows_the_core_sections() {
    let text = draw(&TestState::sample(), 40, 8);
    for needle in ["CPU", "MEM", "NET", "DISK", "PID", "bash"] {
        assert!(
            text.contains(needle),
            "{needle} missing from the 40x8 base frame: {text:?}"
        );
    }
}

#[test]
fn full_view_shows_header_metrics_and_all_sections() {
    let text = draw(&TestState::sample(), 100, 30);
    for needle in [
        "testhost",
        "TestOS 1.0",
        "6.1.0-test",
        "CPU",
        "Memory / Swap",
        "Network",
        "Disks",
        "Processes",
        "1234",
        "bash",
    ] {
        assert!(
            text.contains(needle),
            "{needle} missing from the 100x30 base frame: {text:?}"
        );
    }
}
