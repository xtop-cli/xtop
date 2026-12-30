//! Plugin host: lifecycle, tick/key dispatch and capability routing.
mod collect;
mod context;
mod events;
mod info;
mod lifecycle;
mod state;

#[cfg(test)]
#[path = "../manager_tests.rs"]
mod manager_tests;

#[cfg(test)]
use crate::core::plugins::runtime::{HostState, Plugin};

pub use info::PluginInfo;
pub use state::PluginManager;
