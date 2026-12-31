//! Shared helpers for the CLI integration tests.

#[cfg(target_os = "linux")]
mod catalog;
mod command;
mod config;
mod fixtures;
mod temp;

#[cfg(target_os = "linux")]
pub use catalog::catalog_fixture;
pub use command::{help, xtop};
pub use config::{config_root, with_config_dir};
pub use fixtures::fixture;
#[cfg(target_os = "linux")]
pub use fixtures::wasm_provider_fixture;
pub use temp::temp_dir;
