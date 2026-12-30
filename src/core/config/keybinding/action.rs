#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Quit,
    ToggleHelp,
    NextTheme,
    PreviousTheme,
    RandomTheme,
    NextLayout,
    ToggleFullscreen,
    CycleFullscreen,
    Search,
    OpenCommandPalette,
    Cancel,
    SelectTheme(usize),
    SelectLayout(usize),
    NavigateAddons,
    NavigateEffects,
    NavigateWidgets,
    NavigateThemes,
    NavigateLayouts,
    NavigatePlugins,
    OpenAddon(String, String),
    RunAddonAction(String, String, String),
    CustomAddonAction,
    SelectEffect(Option<String>),
    PreviewWidget(String),
    TogglePlugin(String),
    Noop,
    KillProcess,
    ProcessUp,
    ProcessDown,
    SortByCpu,
}

impl Action {
    /// Whether executing this action changes persisted config (theme/layout).
    /// Used to avoid rewriting `config.json` on every palette Enter.
    pub fn persists(&self) -> bool {
        matches!(
            self,
            Action::Quit
                | Action::NextTheme
                | Action::PreviousTheme
                | Action::RandomTheme
                | Action::NextLayout
                | Action::SelectTheme(_)
                | Action::SelectLayout(_)
                | Action::SelectEffect(_)
                | Action::TogglePlugin(_)
        )
    }
}
