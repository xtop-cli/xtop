//! Runtime addons: installed directories, process host and plugin bridge.

pub(crate) mod discover;
pub(crate) mod effect;
mod frame;
pub(crate) mod host;
pub(crate) mod install;
pub(crate) mod manifest;
pub(crate) mod paths;
pub(crate) mod platform;
pub(crate) mod plugin;
mod source;

pub(crate) use discover::list;
pub(crate) use effect::AddonEffect;
pub(crate) use install::{install_binary, install_source, remove};
pub(crate) use manifest::InstalledAddon;
pub(crate) use plugin::AddonPlugin;
