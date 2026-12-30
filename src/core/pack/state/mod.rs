//! Read-only widget state contract.
//!
//! Every renderer (built-in pack, community pack or plugin) draws against
//! [`WidgetState`] — never against kernel types. The kernel implements this
//! trait over its live state and hands it to the engine.

mod contract;
mod history;
mod mapping;
mod options;
mod theme;
mod view;

pub use contract::WidgetState;
