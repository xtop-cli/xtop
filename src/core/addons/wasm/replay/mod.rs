//! Host-side utilities for runtime widgets: replay a draw list onto a
//! ratatui frame and build the serializable state a guest receives.
//!
//! Only the kernel WASM widget host uses this module; guests never do.

#[allow(clippy::module_inception)]
mod replay;
mod state;

pub use replay::replay;
pub use state::state_from_context;
