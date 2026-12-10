//! Frame-effect host for builds without the `effects` feature.
//!
//! Addon effects need no `xtop-effect-api` dependency: an installed process
//! addon receives the rendered frame and returns an `EffectPatch` that is
//! applied directly to the ratatui buffer.

use crate::core::addons::AddonEffect;

/// Frame-effect host for builds without the `effects` feature.
pub struct EffectHost {
    addon: Option<AddonEffect>,
}

impl EffectHost {
    /// Load an installed effect addon when the config names one.
    pub fn from_config(name: Option<&str>) -> Self {
        Self {
            addon: name
                .filter(|name| !name.is_empty())
                .and_then(AddonEffect::load),
        }
    }

    /// Apply the active addon effect; no-op when idle.
    pub fn apply(&mut self, buffer: &mut ratatui::buffer::Buffer) {
        if let Some(addon) = self.addon.as_mut() {
            addon.apply(buffer);
        }
    }
}
