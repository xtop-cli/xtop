use crate::bootstrap::base_layout_defs;
use crate::core::layout::LayoutMode;

use super::support::{simple_layout, test_state};

#[test]
fn test_custom_layout_keeps_previous_mode() {
    let mut defs = base_layout_defs();
    defs.push(simple_layout("My Custom"));
    defs.push(simple_layout("CPU Focus"));
    let mut state = test_state(defs.clone());

    // Default boot: Base at index 0.
    assert_eq!(state.layout_index, 0);
    assert_eq!(state.layout_mode, LayoutMode::Dashboard);

    // Custom layouts must not reset the mode to Dashboard-as-mode loss;
    // they fall back to the previously active mode (Dashboard here).
    assert!(state.set_layout_by_name("My Custom"));
    assert_eq!(state.layout_mode, LayoutMode::Dashboard);
    assert_eq!(state.current_layout_name(), "My Custom");

    // Built-ins still resolve to their real mode by name.
    assert!(state.set_layout_by_name("CPU Focus"));
    assert_eq!(state.layout_mode, LayoutMode::CpuFocus);
}

#[test]
fn test_layout_cycle_wraps_installed_layouts() {
    // Only Base is embedded; downloaded and user layouts append to it.
    let mut defs = base_layout_defs();
    assert_eq!(defs.len(), 1, "only the primary layout is embedded");
    defs.push(simple_layout("Vertical"));
    defs.push(simple_layout("My Custom"));
    let mut state = test_state(defs);
    assert_eq!(state.current_layout_name(), "Base");

    state.next_layout();
    assert_eq!(state.current_layout_name(), "Vertical");
    state.next_layout();
    assert_eq!(state.current_layout_name(), "My Custom");
    state.next_layout();
    assert_eq!(state.current_layout_name(), "Base");
}
