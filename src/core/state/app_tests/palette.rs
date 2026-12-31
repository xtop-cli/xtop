use crate::bootstrap::base_layout_defs;

use super::support::test_state;

#[test]
fn palette_main_exposes_addon_pages() {
    let mut state = test_state(base_layout_defs());
    state.open_palette();
    let labels: Vec<&str> = state
        .palette
        .entries
        .iter()
        .map(|entry| entry.label.as_str())
        .collect();
    for label in [
        "Addons →",
        "Effects →",
        "Widgets (preview) →",
        "Themes →",
        "Layouts →",
        "Plugins →",
        "Processes (filter) →",
    ] {
        assert!(labels.contains(&label), "missing palette entry {label}");
    }

    use crate::core::state::PalettePage;
    state.palette_navigate_to(PalettePage::Addons);
    assert!(state
        .palette
        .entries
        .iter()
        .any(|entry| entry.label.contains("no runtime addons installed")));
}

#[test]
fn palette_rows_map_to_filtered_entries_for_clicking() {
    use crate::core::state::palette;
    use ratatui::layout::Rect;

    let mut state = test_state(base_layout_defs());
    state.open_palette();
    let area = Rect::new(0, 0, 80, 24);
    let list = palette::list_area(area);
    assert!(list.height > 0);
    assert_eq!(palette::row_index(&state, area, list.y), Some(0));
    assert_eq!(palette::row_index(&state, area, list.y + 1), Some(1));
    assert_eq!(palette::row_index(&state, area, list.bottom()), None);
    state.palette_select_filtered(2);
    assert_eq!(state.palette.selected, 2);
}
