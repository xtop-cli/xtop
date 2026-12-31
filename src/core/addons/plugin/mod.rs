//! `Plugin` bridge for installed `process_json_v1` addons.

mod bridge;
mod capability;
mod lifecycle;
mod transport;

pub(crate) use bridge::AddonPlugin;
