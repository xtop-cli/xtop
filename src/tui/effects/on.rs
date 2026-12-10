//! Frame-effect host compiled when the `effects` feature is on.
//!
//! `"fade"` stays the built-in compile-time effect. Any other configured id
//! loads an installed runtime effect addon, which applies its patch directly
//! to the buffer and needs no `xtop-effect-api` dependency.

use std::time::Instant;

use ratatui::buffer::Buffer;
use xtop_effect_api::Effect;
use xtop_effect_fade::FadeEffect;

use crate::core::addons::AddonEffect;

enum ActiveEffect {
    Builtin(Box<dyn Effect>),
    Addon(AddonEffect),
}

/// Runtime state of the frame-effect host.
pub struct EffectHost {
    /// When the run loop started; the built-in effect clock (`elapsed` grows
    /// from here, never resets).
    started: Instant,
    /// The active effect, when the config named one we know.
    effect: Option<ActiveEffect>,
}

impl EffectHost {
    /// Create the host from the persisted `effect` config value.
    pub fn from_config(name: Option<&str>) -> Self {
        let effect = match name {
            Some(name) if name == "fade" => builtin_effect(name).map(ActiveEffect::Builtin),
            Some(name) if !name.is_empty() => AddonEffect::load(name).map(ActiveEffect::Addon),
            _ => None,
        };
        Self {
            started: Instant::now(),
            effect,
        }
    }

    /// Apply the active effect to a rendered frame (after layout, before
    /// flush). No-op when no effect is active.
    pub fn apply(&mut self, buffer: &mut Buffer) {
        match self.effect.as_mut() {
            Some(ActiveEffect::Builtin(effect)) => {
                effect.on_frame(buffer, self.started.elapsed());
            }
            Some(ActiveEffect::Addon(effect)) => effect.apply(buffer),
            None => {}
        }
    }
}

/// Map a built-in config value to an effect instance. The only built-in id
/// is `"fade"`.
fn builtin_effect(name: &str) -> Option<Box<dyn Effect>> {
    if name == "fade" {
        Some(Box::new(FadeEffect))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::builtin_effect;

    #[test]
    fn fade_config_value_selects_the_fade_effect() {
        let effect = builtin_effect("fade").expect("fade must resolve");
        assert_eq!(effect.manifest().id, "fade");
    }

    #[test]
    fn other_names_select_no_builtin_effect() {
        assert!(builtin_effect("").is_none());
        assert!(builtin_effect("wipe").is_none());
    }
}
