//! Runtime effect addon host driven by the `frame` method.

mod transport;

use std::time::{Duration, Instant};

use ratatui::buffer::Buffer;
use xtop_addon_api::{AddonKind, EffectPatch};

use crate::core::addons::{discover, frame};
use transport::EffectHost;

const FRAME_TIMEOUT: Duration = Duration::from_millis(200);
const MAX_FRAME_CELLS: usize = 20_000;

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

    /// Send this frame to the addon and apply its patch when it answers.
    pub(crate) fn apply(&mut self, buffer: &mut Buffer) {
        let count = buffer.area.width as usize * buffer.area.height as usize;
        if count > MAX_FRAME_CELLS {
            self.warn(format!(
                "frame has {count} cells (max {MAX_FRAME_CELLS}); skipping"
            ));
            return;
        }
        let elapsed = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let frame = frame::to_frame(buffer, elapsed);
        let params = match serde_json::to_value(&frame) {
            Ok(value) => value,
            Err(error) => {
                self.warn(format!("failed to encode frame: {error}"));
                return;
            }
        };
        match self.host.request_timeout("frame", params, FRAME_TIMEOUT) {
            Ok(value) => match serde_json::from_value::<EffectPatch>(value) {
                Ok(patch) => {
                    frame::apply_patch(buffer, &patch);
                    self.warned = false;
                }
                Err(error) => self.warn(format!("invalid effect patch: {error}")),
            },
            Err(error) => self.warn(format!("frame skipped: {error}")),
        }
    }

    fn warn(&mut self, message: String) {
        if !self.warned {
            eprintln!("[addon:effect:{}] {message}", self.id);
            self.warned = true;
        }
    }
}
