use super::support::{draw, TestState};

#[test]
fn renders_without_panicking_at_minimum_and_tiny_sizes() {
    let state = TestState::sample();
    for (width, height) in [(40, 8), (20, 4), (1, 1), (60, 14), (80, 24), (120, 40)] {
        let text = draw(&state, width, height);
        assert!(
            !text.is_empty() || width == 0 || height == 0,
            "expected a painted frame at {width}x{height}"
        );
    }
}
