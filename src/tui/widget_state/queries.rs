use crate::core::state::app::AppState;
use crate::core::state::view::FullScreenWidget;
use xtop_addon_api::model::ProcessInfo;

pub(super) fn sort_desc(state: &AppState) -> bool {
    // Descending default (CPU%/Mem high-first); the sort key toggles the
    // direction of the active column before advancing (app.rs cycle_sort).
    state.process_sort_desc
}

pub(super) fn fullscreen_label(state: &AppState) -> Option<&str> {
    if state.full_screen_widget == FullScreenWidget::None {
        None
    } else {
        Some(state.full_screen_widget.label())
    }
}

pub(super) fn process_view(state: &AppState) -> Vec<&ProcessInfo> {
    let Some(snap) = state.snapshot_cache() else {
        return Vec::new();
    };
    state.sorted_processes(snap)
}

pub(super) fn logical_core_count() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

pub(super) fn widget_options(state: &AppState) -> Option<&serde_json::Value> {
    // Set by the render engine around each pack-widget render call (the
    // active layout node's `options`); None outside renders, for widget
    // instances without options, and for plugin widget renders.
    state.active_widget_options.as_ref()
}
