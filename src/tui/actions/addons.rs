use crate::core::state::view::{InputMode, PalettePage};
use crate::core::state::AppState;

impl AppState {
    pub(super) fn action_open_addon(&mut self, kind: &str, id: &str) {
        self.palette.addon = Some((kind.to_string(), id.to_string()));
        self.palette_navigate_to(PalettePage::AddonActions);
    }

    pub(super) fn action_run_addon(&mut self, kind: &str, id: &str, action: &str) {
        let params = self.addon_action_params(id, action);
        self.run_addon_action_notice(kind, id, action, &params);
    }

    pub(super) fn action_custom_addon(&mut self) {
        if let Some(target) = self.palette.addon.clone() {
            self.addon_target = Some(target);
            self.addon_input.clear();
            self.close_palette();
            self.input_mode = InputMode::AddonAction;
        }
    }
}
