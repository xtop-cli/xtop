use crate::core::state::AppState;

impl AppState {
    pub(super) fn action_select_theme(&mut self, index: usize) {
        self.selected_theme_index = index;
        self.apply_theme();
    }

    pub(super) fn action_select_layout(&mut self, index: usize) {
        if index < self.layout_defs.len() {
            self.layout_index = index;
            self.sync_layout_mode();
            self.full_screen_widget = crate::core::state::view::FullScreenWidget::None;
        }
    }

    pub(super) fn action_random_theme(&mut self) {
        let n = self.themes.len();
        if n > 1 {
            let next = (self.selected_theme_index + 7) % n;
            self.selected_theme_index = next;
            self.apply_theme();
        }
    }
}
