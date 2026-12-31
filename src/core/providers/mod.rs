//! Providers area: data sources that feed the state.
//!
//! `composite` merges several providers; `sinf` implements the main
//! cross-platform provider with per-OS probes under its `platform` tree.

mod composite;

pub mod sinf;

pub use composite::*;
