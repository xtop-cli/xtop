//! Shared probes used by more than one platform.

mod env;
mod gpu;

pub use env::{desktop_env, shell};
pub use gpu::*;
