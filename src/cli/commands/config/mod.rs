//! Config and asset management: catalog downloads, paths and base generation.

mod base;
mod command;
mod get;
mod list;
mod path;
mod reset;
mod set;
mod validate;

pub use base::generate_base_config;
pub use command::config_command;
