//! Developer tooling that edits the kernel source tree.
//!
//! These commands are intentionally separate from the user-facing commands:
//! they require a checkout, `cargo` and sometimes `git`, and they modify
//! `Cargo.toml` or source files.

mod manifest;
pub mod plugins;
mod source;
pub mod widget;
