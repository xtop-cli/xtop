//! Frame-effect host for installed effect addons.
//!
//! An installed process addon receives the rendered frame and returns an
//! `EffectPatch` that is applied directly to the ratatui buffer.

use crate::core::addons::AddonEffect;

/// Frame-effect host.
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

    /// Id of the active effect, if any.
    pub fn name(&self) -> Option<&str> {
        self.addon.as_ref().map(|addon| addon.id())
    }

    /// Apply the active addon effect; no-op when idle.
    pub fn apply(&mut self, buffer: &mut ratatui::buffer::Buffer) {
        if let Some(addon) = self.addon.as_mut() {
            addon.apply(buffer);
        }
    }
}
