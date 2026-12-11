//! Golden wire test: the fully populated state must match the v1 fixture.

use serde_json::Value;

use crate::core::addons::contract::widget::State;

use super::support;

const FIXTURE: &str = include_str!("fixtures/widget-contract-v1.json");

#[test]
fn state_wire_shape_matches_the_v1_fixture() {
    let wire = serde_json::to_string(&support::golden_state()).expect("state serializes");
    let actual: Value = serde_json::from_str(&wire).expect("wire JSON parses");
    let expected: Value = serde_json::from_str(FIXTURE).expect("fixture is valid JSON");
    assert_eq!(actual, expected);
}

#[test]
fn fixture_deserializes_into_state() {
    let state: State = serde_json::from_str(FIXTURE).expect("fixture decodes");
    assert_eq!(state.tick, 42);
    assert_eq!(state.snapshot.processes[0].pid, 1000);
    assert_eq!(state.snapshot.details.dns_servers.len(), 2);
}

#[test]
#[ignore = "regenerates the widget contract v1 fixture"]
fn regenerate_fixture() {
    let json = serde_json::to_string_pretty(&support::golden_state()).expect("state serializes");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/core/addons/contract/widget/tests/fixtures/widget-contract-v1.json");
    std::fs::write(path, format!("{json}\n")).expect("fixture written");
}
