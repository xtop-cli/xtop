use crate::core::state::AppState;

impl AppState {
    pub(super) fn action_toggle_plugin(&mut self, id: &str) {
        let enabled = !self.is_plugin_enabled(id);
        let _ = self.set_plugin_enabled(id, enabled);
        self.rebuild_palette();
    }
}
