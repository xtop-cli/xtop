use crate::core::state::AppState;

impl AppState {
    pub(super) fn action_select_effect(&mut self, name: Option<&str>) {
        self.effect = name.map(str::to_string);
        self.notify(match name {
            Some(name) => format!("Effect: {name}"),
            None => "Effect: disabled".to_string(),
        });
    }

    pub(super) fn action_preview_widget(&mut self, name: &str) {
        self.preview_widget = Some(name.to_string());
        self.notify(format!("Previewing widget {name} · Esc or click to close"));
    }
}
