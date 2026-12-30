//! Shared helpers for the CLI integration tests.

mod catalog;
mod command;
mod fixtures;
mod temp;

pub use catalog::catalog_fixture;
pub use command::{help, xtop};
pub use fixtures::fixture;
#[cfg(target_os = "linux")]
pub use fixtures::wasm_provider_fixture;
pub use temp::temp_dir;
