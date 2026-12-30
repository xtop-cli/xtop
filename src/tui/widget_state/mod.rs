//! Kernel implementation of the widget renderer contract
//! ([`crate::core::pack::WidgetState`]).
//!
//! This is the single door widget packs cross: they render against this view
//! and never touch kernel types.

mod contract;
mod queries;
