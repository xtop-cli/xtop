//! CLI frontend: argument dispatch and user-facing commands.
//!
//! The CLI consumes [`crate::core`]. The only deliberate edge into the TUI
//! is `commands::tui`, which launches the interactive app; everything else
//! here is headless or source-management tooling.

mod commands;
mod dispatch;
pub(crate) mod format;
mod global;
pub(crate) mod help;
mod platform;
mod routes;

pub use dispatch::run;
