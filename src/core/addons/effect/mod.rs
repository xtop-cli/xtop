//! Runtime effect addon host driven by the `frame` method.

mod apply;
mod transport;

use std::time::Instant;

use xtop_addon_api::AddonKind;

use crate::core::addons::discover;
use transport::EffectHost;

/// An installed effect addon (process or wasm via provider).
pub(crate) struct AddonEffect {
    id: String,
    host: EffectHost,
    started: Instant,
    warned: bool,
}

impl AddonEffect {
    /// Load the installed effect addon named by the persisted config value.
    pub(crate) fn load(name: &str) -> Option<Self> {
        let addon = discover::list(AddonKind::Effect)
            .into_iter()
            .find(|addon| addon.manifest.id == name)?;
        let entrypoint = addon.entrypoint?;
        let host = match EffectHost::for_protocol(addon.manifest.protocol, entrypoint) {
            Ok(host) => host,
            Err(error) => {
                eprintln!("[addon:effect:{}] {error}", addon.manifest.id);
                return None;
            }
        };
        Some(Self {
            id: addon.manifest.id,
            host,
            started: Instant::now(),
            warned: false,
        })
    }

    /// Test and host constructor for one process effect entrypoint.
    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn new(id: String, entrypoint: std::path::PathBuf) -> Self {
        Self {
            id,
            host: EffectHost::process(entrypoint),
            started: Instant::now(),
            warned: false,
        }
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }
}
