//! Processes frame title with filter or sort direction.

use crate::core::pack::WidgetState;

pub(super) fn frame_title(state: &dyn WidgetState) -> String {
    if !state.search_query().is_empty() {
        format!("Processes (filter: {})", state.search_query())
    } else {
        let direction = if state.process_sort_desc() {
            "▼"
        } else {
            "▲"
        };
        format!(
            "Processes (sort: {} {})",
            state.process_sort_label(),
            direction
        )
    }
}
