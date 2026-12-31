use crate::core::state::view::{InputMode, PalettePage};
use crate::core::state::AppState;

impl AppState {
    pub(crate) fn open_palette(&mut self) {
        self.palette.open = true;
        self.palette.query.clear();
        self.palette.selected = 0;
        self.palette.page = PalettePage::Main;
        self.palette.addon = None;
        self.palette.pressed = None;
        self.rebuild_palette();
    }

    pub(crate) fn palette_navigate_to(&mut self, page: PalettePage) {
        self.palette.page = page;
        self.palette.query.clear();
        self.palette.selected = 0;
        self.palette.pressed = None;
        self.rebuild_palette();
    }

    pub(crate) fn close_palette(&mut self) {
        self.palette.open = false;
        self.palette.page = PalettePage::Main;
        self.palette.addon = None;
        self.palette.pressed = None;
        self.input_mode = InputMode::Normal;
    }
}
