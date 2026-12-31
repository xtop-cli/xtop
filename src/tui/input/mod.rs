//! TUI key mapping and mode dispatch.

mod addon;
mod dispatch;
mod keymap;
mod normal;
mod palette;
mod search;

pub(crate) use dispatch::handle_key;
pub(crate) use keymap::key_event_to_str;
