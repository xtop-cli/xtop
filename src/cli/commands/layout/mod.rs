//! Layout management: list installed layouts, set the active layout, inspect
//! the catalog, download layouts and validate layout files.

mod available;
mod catalog;
mod check;
mod command;
mod current;
mod list;
mod set;
mod show;
mod source;

pub use command::layout_command;
