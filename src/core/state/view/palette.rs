use crate::core::config::keybinding::Action;

#[derive(Clone, Debug, PartialEq)]
pub struct PaletteEntry {
    pub label: String,
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PalettePage {
    Main,
    Addons,
    AddonActions,
    Effects,
    Widgets,
    Themes,
    Layouts,
    Plugins,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaletteState {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub entries: Vec<PaletteEntry>,
    pub filtered: Vec<usize>,
    pub page: PalettePage,
    /// Addon selected on [`PalettePage::AddonActions`], as (kind, id).
    pub addon: Option<(String, String)>,
    /// Row pressed by the mouse, for click-to-activate.
    pub pressed: Option<usize>,
}

impl PaletteState {
    pub fn title(&self) -> &str {
        match self.page {
            PalettePage::Main => "Command Bar",
            PalettePage::Addons => "Addons",
            PalettePage::AddonActions => "Addon Actions",
            PalettePage::Effects => "Select Effect",
            PalettePage::Widgets => "Widget Preview",
            PalettePage::Themes => "Select Theme",
            PalettePage::Layouts => "Select Layout",
            PalettePage::Plugins => "Plugins",
        }
    }
}
