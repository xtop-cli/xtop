//! Runtime addons: installed directories, process host and plugin bridge.

pub(crate) mod contract;
pub(crate) mod discover;
pub(crate) mod effect;
pub(crate) mod extension;
mod frame;
pub(crate) mod host;
pub(crate) mod install;
pub(crate) mod manifest;
pub(crate) mod metadata;
pub(crate) mod paths;
pub(crate) mod platform;
pub(crate) mod plugin;
mod source;
pub(crate) mod wasm;

pub(crate) use discover::find;
pub(crate) use discover::list;
pub(crate) use effect::AddonEffect;
pub(crate) use extension::execute as execute_extension;
pub(crate) use install::{install_binary, install_source, remove, remove_kind};
pub(crate) use manifest::InstalledAddon;
pub(crate) use plugin::AddonPlugin;
