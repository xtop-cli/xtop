//! Reusable kernel core: configuration, providers, state, themes and plugins.
//!
//! `core` is frontend-agnostic. It must not import `crate::cli` or
//! `crate::tui`; both frontends consume it through this module.

pub(crate) mod addons;
pub mod assets;
pub mod config;
pub mod layout;
pub mod plugin_contract;
pub mod plugins;
pub mod providers;
pub mod render;
pub mod state;
pub mod theme;
