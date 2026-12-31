//! Layer subsystem: manifests, discovery, runtime hosts, providers, config and
//! the installer/catalog.

mod builtin;
mod catalog;
mod config;
mod description;
mod discover;
mod install;
mod manifest;
mod paths;
mod runtime;
mod theme;

pub(crate) use builtin::{builtin_system_manifest, is_system};
pub(crate) use config::{load_config, reset_config, set_config_value};
pub(crate) use description::from_manifest;
pub(crate) use discover::{find, summaries};
pub(crate) use install::{install_layer, InstallLayerRequest};
pub(crate) use manifest::InstalledLayer;
pub(crate) use paths::{layer_dir, valid_name, SYSTEM_LAYER};
pub(crate) use runtime::{provider_available, LayerSession, ProviderBridge, RenderInput};
pub(crate) use theme::to_layer_theme;
