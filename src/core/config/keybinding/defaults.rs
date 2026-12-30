use super::model::*;

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            quit: vec_one_q(),
            help: vec_one_question(),
            next_theme: vec_one_t(),
            prev_theme: vec_one_shift_t(),
            next_layout: vec_one_l(),
            toggle_fullscreen: vec_one_f(),
            cycle_fullscreen: vec_one_shift_f(),
            search: vec_one_ctrl_f(),
            command_palette: vec_one_ctrl_p(),
            cancel: vec_one_escape(),
            kill_process: vec_one_k(),
            process_up: vec_one_up(),
            process_down: vec_one_down(),
            cycle_sort: vec_one_s(),
        }
    }
}
