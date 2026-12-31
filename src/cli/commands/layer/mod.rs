//! `xtop layer`: install, inspect, select and run layers.

mod config_cmd;
mod dispatch;
mod info;
mod install;
mod run;
mod select;

pub(crate) use dispatch::{layer_command, maybe_layer_command};
