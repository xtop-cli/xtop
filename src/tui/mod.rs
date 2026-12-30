//! TUI frontend: run loop, terminal lifecycle, screen composition, overlays,
//! layout rendering and frame effects.
//!
//! The TUI consumes [`crate::core`] and never the CLI. Platform-specific
//! terminal code lives under `platform` (`unix`, `windows`, fallback);
//! shared terminal primitives live in `terminal_common`.
//!
//! - [`terminal`]       platform terminal backend facade
//! - [`run()`]          interactive event/tick loop
//! - [`input`]          key mapping and mode dispatch
//! - [`screen`]         top-level composition (fullscreen, minimal, layout)
//! - [`layout`]         layout engine: rect split + widget pack resolution
//! - [`base`]           native sinf-backed `base` widget (embedded)
//! - [`effects`]        optional frame-effect host (feature `effects`)
//! - [`overlay`]        kernel-owned UI chrome (help, command palette)

mod actions;
pub mod base;
#[cfg(test)]
mod command_bar_tests;
pub mod effects;
pub mod input;
mod layers;
pub mod layout;
mod mouse;
pub mod overlay;
mod packs;
mod platform;
pub mod run;
pub mod screen;
pub mod terminal;
pub(crate) mod terminal_common;
mod widget_state;

pub use run::{run, run_layer};
