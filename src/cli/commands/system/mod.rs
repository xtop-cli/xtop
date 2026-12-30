//! `xtop info` and `xtop doctor`: diagnostics without starting the TUI.

mod check;
mod checks;
mod doctor;
mod info;
mod inventory;
mod probe;

pub(crate) use doctor::doctor_command;
pub(crate) use info::info_command;
