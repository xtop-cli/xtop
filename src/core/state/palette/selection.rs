use crate::core::config::keybinding::Action;
use crate::core::state::save_config;
use crate::core::state::AppState;

impl AppState {
    pub(crate) fn palette_filter(&mut self) {
        let q = self.palette.query.to_lowercase();
        self.palette.filtered = self
            .palette
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| q.is_empty() || e.label.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        if !self.palette.filtered.is_empty() {
            self.palette.selected = self.palette.selected.min(self.palette.filtered.len() - 1);
        } else {
            self.palette.selected = 0;
        }
    }

    pub(crate) fn palette_select_next(&mut self) {
        if !self.palette.filtered.is_empty() {
            self.palette.selected = (self.palette.selected + 1) % self.palette.filtered.len();
        }
    }

    pub(crate) fn palette_select_prev(&mut self) {
        if !self.palette.filtered.is_empty() {
            self.palette.selected = if self.palette.selected == 0 {
                self.palette.filtered.len() - 1
            } else {
                self.palette.selected - 1
            };
        }
    }

    /// Select a filtered row by index (mouse and tests).
    pub(crate) fn palette_select_filtered(&mut self, index: usize) {
        if index < self.palette.filtered.len() {
            self.palette.selected = index;
        }
    }

    pub(crate) fn palette_selected_action(&self) -> Option<Action> {
        self.palette
            .filtered
            .get(self.palette.selected)
            .and_then(|&i| self.palette.entries.get(i))
            .map(|e| e.action.clone())
    }

    /// Activate the selected entry, persisting config-changing actions.
    pub(crate) fn activate_palette_selection(&mut self) {
        if let Some(action) = self.palette_selected_action() {
            self.execute_action(&action);
            if action.persists() {
                save_config(self);
            }
        }
    }
}
