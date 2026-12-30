//! Theme management: list, show the current theme, set it, inspect the
//! catalog, download themes and print the themes directory.

mod available;
mod command;
mod current;
mod fetch;
mod list;
mod resolve;
mod set;
mod show;

#[cfg(test)]
mod tests;

pub use command::theme_command;
pub use set::set_theme;
