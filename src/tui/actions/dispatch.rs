use crate::core::config::keybinding::Action;
use crate::core::state::view::InputMode;
use crate::core::state::AppState;

impl AppState {
    pub(crate) fn execute_action(&mut self, action: &Action) {
        match action {
            Action::Quit => self.quit(),
            Action::ToggleHelp => self.toggle_help(),
            Action::NextTheme => self.next_theme(),
            Action::PreviousTheme => self.previous_theme(),
            Action::NextLayout => self.next_layout(),
            Action::ToggleFullscreen => self.toggle_fullscreen(),
            Action::CycleFullscreen => self.cycle_fullscreen_widget(),
            Action::Search => {
                self.close_palette();
                self.start_search();
                return;
            }
            Action::OpenCommandPalette => {}
            Action::Cancel => {
                if self.show_help {
                    self.toggle_help();
                }
            }
            Action::SelectTheme(i) => self.action_select_theme(*i),
            Action::SelectLayout(i) => self.action_select_layout(*i),
            Action::NavigateAddons
            | Action::NavigateEffects
            | Action::NavigateWidgets
            | Action::NavigateThemes
            | Action::NavigateLayouts
            | Action::NavigatePlugins => {
                self.action_navigate_palette(action);
                return;
            }
            Action::OpenAddon(kind, id) => {
                self.action_open_addon(kind, id);
                return;
            }
            Action::RunAddonAction(kind, id, action) => {
                self.action_run_addon(kind, id, action);
            }
            Action::CustomAddonAction => {
                self.action_custom_addon();
                return;
            }
            Action::SelectEffect(name) => self.action_select_effect(name.as_deref()),
            Action::PreviewWidget(name) => self.action_preview_widget(name),
            Action::TogglePlugin(id) => {
                self.action_toggle_plugin(id);
                return;
            }
            Action::Noop => return,
            Action::KillProcess => self.action_kill_process(),
            Action::ProcessUp => self.process_select_prev(),
            Action::ProcessDown => self.process_select_next(),
            Action::SortByCpu => {
                self.cycle_sort();
            }
            Action::RandomTheme => self.action_random_theme(),
        }
        // Close palette after executing any action (except navigation which returns above)
        if self.input_mode == InputMode::CommandPalette {
            self.close_palette();
        }
    }
}
