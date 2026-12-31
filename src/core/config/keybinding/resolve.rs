use super::action::Action;
use super::model::Keybindings;

impl Keybindings {
    pub fn resolve(&self, key_str: &str) -> Option<Action> {
        if self.quit.contains(&key_str.to_string()) {
            return Some(Action::Quit);
        }
        if self.help.contains(&key_str.to_string()) {
            return Some(Action::ToggleHelp);
        }
        if self.next_theme.contains(&key_str.to_string()) {
            return Some(Action::NextTheme);
        }
        if self.prev_theme.contains(&key_str.to_string()) {
            return Some(Action::PreviousTheme);
        }
        if self.next_layout.contains(&key_str.to_string()) {
            return Some(Action::NextLayout);
        }
        if self.toggle_fullscreen.contains(&key_str.to_string()) {
            return Some(Action::ToggleFullscreen);
        }
        if self.cycle_fullscreen.contains(&key_str.to_string()) {
            return Some(Action::CycleFullscreen);
        }
        if self.search.contains(&key_str.to_string()) {
            return Some(Action::Search);
        }
        if self.command_palette.contains(&key_str.to_string()) {
            return Some(Action::OpenCommandPalette);
        }
        if self.cancel.contains(&key_str.to_string()) {
            return Some(Action::Cancel);
        }
        if self.kill_process.contains(&key_str.to_string()) {
            return Some(Action::KillProcess);
        }
        if self.process_up.contains(&key_str.to_string()) {
            return Some(Action::ProcessUp);
        }
        if self.process_down.contains(&key_str.to_string()) {
            return Some(Action::ProcessDown);
        }
        if self.cycle_sort.contains(&key_str.to_string()) {
            return Some(Action::SortByCpu);
        }
        None
    }
}
