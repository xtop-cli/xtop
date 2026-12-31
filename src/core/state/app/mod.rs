//! Live application state: system sampling per tick, layout/theme/process
//! control, plugins.
//!
//! `AppState` fields live in `state`; the inherent API is split by concern
//! into sibling modules: `init`, `plugins`, `settings`, `processes`, `tick`
//! and `ui`. Fields stay private to this module tree so the split does not
//! change the public surface.

mod init;
mod plugins;
mod processes;
mod settings;
mod state;
mod tick;
mod ui;

pub use state::AppState;
