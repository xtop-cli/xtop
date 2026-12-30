use super::addon_actions_page;
use super::addons_page;
use super::effects_page;
use super::layouts_page;
use super::main_page;
use super::plugins_page;
use super::themes_page;
use super::widgets_page;
use crate::core::state::view::PalettePage;
use crate::core::state::AppState;

impl AppState {
    pub(crate) fn rebuild_palette(&mut self) {
        self.palette.entries.clear();
        match self.palette.page {
            PalettePage::Main => main_page::build(self),
            PalettePage::Addons => addons_page::build(self),
            PalettePage::AddonActions => addon_actions_page::build(self),
            PalettePage::Effects => effects_page::build(self),
            PalettePage::Widgets => widgets_page::build(self),
            PalettePage::Themes => themes_page::build(self),
            PalettePage::Layouts => layouts_page::build(self),
            PalettePage::Plugins => plugins_page::build(self),
        }
        self.palette_filter();
    }
}
