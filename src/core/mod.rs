//! Reusable kernel core: configuration, providers, state, themes and plugins.
//!
//! `core` is frontend-agnostic. It must not import `crate::cli` or
//! `crate::tui`; both frontends consume it through this module.

pub(crate) mod addons;
pub mod assets;
pub mod config;
pub(crate) mod layers;
pub mod layout;
pub mod pack;
pub mod plugins;
pub mod providers;
pub mod state;
pub mod theme;
