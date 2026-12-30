//! CLI commands: dispatch targets for the `xtop` binary.
//!
//! Commands consume [`crate::core`]; only [`tui`] crosses into the TUI
//! frontend. Shared assembly lives in `crate::bootstrap`; asset helpers in
//! `core::assets`.

pub mod addon;
pub mod completions;
pub mod config;
pub mod connections;
mod download;
pub mod hardware;
pub mod layer;
pub mod layout;
mod monitor;
pub mod processes;
pub mod status;
pub mod system;
pub mod theme;
pub mod tui;
pub mod update;
pub mod watch;
