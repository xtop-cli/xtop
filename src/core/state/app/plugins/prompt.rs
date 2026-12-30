use super::super::AppState;
use crate::core::state::view::InputMode;

impl AppState {
    /// Submit the custom addon action prompt (`action [params]`).
    pub fn submit_addon_input(&mut self) {
        let line = std::mem::take(&mut self.addon_input);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            self.notify("Type an action name first");
            return;
        }
        let (action, params) = trimmed
            .split_once(char::is_whitespace)
            .map(|(action, params)| (action, params.trim()))
            .unwrap_or((trimmed, ""));
        let Some((kind, id)) = self.addon_target.take() else {
            self.input_mode = InputMode::Normal;
            return;
        };
        self.input_mode = InputMode::Normal;
        self.run_addon_action_notice(&kind, &id, action, params);
    }
}
