//! Keybinding model: config-driven key -> Action resolution.
mod action;
mod defaults;
mod model;
mod resolve;

#[cfg(test)]
mod tests;

pub use action::Action;
pub use model::Keybindings;
