use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keybindings {
    #[serde(default = "vec_one_q")]
    pub quit: Vec<String>,
    #[serde(default = "vec_one_question")]
    pub help: Vec<String>,
    #[serde(default = "vec_one_t")]
    pub next_theme: Vec<String>,
    #[serde(default = "vec_one_shift_t")]
    pub prev_theme: Vec<String>,
    #[serde(default = "vec_one_l")]
    pub next_layout: Vec<String>,
    #[serde(default = "vec_one_f")]
    pub toggle_fullscreen: Vec<String>,
    #[serde(default = "vec_one_shift_f")]
    pub cycle_fullscreen: Vec<String>,
    #[serde(default = "vec_one_ctrl_f")]
    pub search: Vec<String>,
    #[serde(default = "vec_one_ctrl_p")]
    pub command_palette: Vec<String>,
    #[serde(default = "vec_one_escape")]
    pub cancel: Vec<String>,
    #[serde(default = "vec_one_k")]
    pub kill_process: Vec<String>,
    #[serde(default = "vec_one_up")]
    pub process_up: Vec<String>,
    #[serde(default = "vec_one_down")]
    pub process_down: Vec<String>,
    #[serde(default = "vec_one_s")]
    pub cycle_sort: Vec<String>,
}

pub(super) fn vec_one_q() -> Vec<String> {
    vec!["q".into()]
}
pub(super) fn vec_one_question() -> Vec<String> {
    vec!["?".into()]
}
pub(super) fn vec_one_t() -> Vec<String> {
    vec!["t".into()]
}
pub(super) fn vec_one_shift_t() -> Vec<String> {
    vec!["T".into()]
}
pub(super) fn vec_one_l() -> Vec<String> {
    vec!["l".into()]
}
pub(super) fn vec_one_f() -> Vec<String> {
    vec!["f".into()]
}
pub(super) fn vec_one_shift_f() -> Vec<String> {
    vec!["F".into()]
}
pub(super) fn vec_one_ctrl_f() -> Vec<String> {
    vec!["ctrl+f".into()]
}
pub(super) fn vec_one_ctrl_p() -> Vec<String> {
    vec!["ctrl+p".into(), "ctrl+P".into(), "/".into()]
}
pub(super) fn vec_one_escape() -> Vec<String> {
    vec!["escape".into()]
}
pub(super) fn vec_one_k() -> Vec<String> {
    vec!["k".into()]
}
pub(super) fn vec_one_up() -> Vec<String> {
    vec!["up".into()]
}
pub(super) fn vec_one_down() -> Vec<String> {
    vec!["down".into()]
}
pub(super) fn vec_one_s() -> Vec<String> {
    vec!["s".into()]
}
