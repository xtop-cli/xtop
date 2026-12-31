use super::super::*;

#[test]
fn test_layout_mode_next() {
    assert_eq!(LayoutMode::Dashboard.next(), LayoutMode::Vertical);
    assert_eq!(LayoutMode::Vertical.next(), LayoutMode::Horizontal);
    assert_eq!(LayoutMode::Horizontal.next(), LayoutMode::CpuFocus);
    assert_eq!(LayoutMode::CpuFocus.next(), LayoutMode::MemoryFocus);
    assert_eq!(LayoutMode::MemoryFocus.next(), LayoutMode::NetworkFocus);
    assert_eq!(LayoutMode::NetworkFocus.next(), LayoutMode::ProcessFocus);
    assert_eq!(LayoutMode::ProcessFocus.next(), LayoutMode::Dashboard);
}

#[test]
fn test_layout_mode_label_roundtrip() {
    for mode in [
        LayoutMode::Dashboard,
        LayoutMode::Vertical,
        LayoutMode::Horizontal,
        LayoutMode::CpuFocus,
        LayoutMode::MemoryFocus,
        LayoutMode::NetworkFocus,
        LayoutMode::ProcessFocus,
    ] {
        assert_eq!(LayoutMode::from_label(mode.label()), Some(mode));
    }
    assert_eq!(LayoutMode::from_label("My Custom"), None);
}

#[test]
fn test_layout_mode_helpers() {
    let defs = crate::core::layout::default_layouts();
    assert_eq!(
        layout_index_from_mode(LayoutMode::CpuFocus, &defs),
        0,
        "only Dashboard is embedded; missing modes fall back to index 0"
    );
    assert_eq!(mode_from_layout_index(3), LayoutMode::CpuFocus);
    assert_eq!(mode_from_layout_index(42), LayoutMode::Dashboard);
    assert_eq!(
        layout_mode_for_name("My Custom", LayoutMode::Vertical),
        LayoutMode::Vertical
    );
    assert_eq!(
        layout_mode_for_name("Dashboard", LayoutMode::Vertical),
        LayoutMode::Dashboard
    );
}
