use crate::core::config::keybinding::Action;
use crate::core::state::view::PalettePage;
use crate::core::state::AppState;

impl AppState {
    pub(super) fn action_navigate_palette(&mut self, action: &Action) {
        let page = match action {
            Action::NavigateAddons => PalettePage::Addons,
            Action::NavigateEffects => PalettePage::Effects,
            Action::NavigateWidgets => PalettePage::Widgets,
            Action::NavigateThemes => PalettePage::Themes,
            Action::NavigateLayouts => PalettePage::Layouts,
            Action::NavigatePlugins => PalettePage::Plugins,
            _ => return,
        };
        self.palette_navigate_to(page);
    }
}
