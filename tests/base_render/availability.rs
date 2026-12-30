use super::support::{draw, TestState};

#[test]
fn empty_state_waits_for_the_first_sample() {
    let text = draw(&TestState::empty(), 40, 8);
    assert!(text.contains("waiting"), "{text:?}");
}

#[test]
fn per_core_temperatures_are_drawn_when_available() {
    let text = draw(&TestState::sample(), 100, 30);
    assert!(
        text.contains('°'),
        "expected a temperature readout: {text:?}"
    );
}
