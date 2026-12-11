//! Runtime effect addon host driven by the `frame` process method.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::contract::{AddonKind, AddonProtocol, EffectPatch};
use ratatui::buffer::Buffer;

use crate::core::addons::host::ProcessHost;
use crate::core::addons::{discover, frame};

const FRAME_TIMEOUT: Duration = Duration::from_millis(200);
const MAX_FRAME_CELLS: usize = 20_000;

/// An installed `process_json_v1` effect addon.
pub(crate) struct AddonEffect {
    id: String,
    host: ProcessHost,
    started: Instant,
    warned: bool,
}

impl AddonEffect {
    /// Load the installed effect addon named by the persisted config value.
    pub(crate) fn load(name: &str) -> Option<Self> {
        let addon = discover::list(AddonKind::Effect)
            .into_iter()
            .find(|addon| addon.manifest.id == name)?;
        if addon.manifest.protocol != AddonProtocol::ProcessJsonV1 {
            eprintln!(
                "[addon:effect:{}] unsupported protocol {}",
                addon.manifest.id,
                addon.manifest.protocol.as_str()
            );
            return None;
        }
        let entrypoint = addon.entrypoint?;
        Some(Self::new(addon.manifest.id, entrypoint))
    }

    /// Test and host constructor for one effect entrypoint.
    pub(crate) fn new(id: String, entrypoint: PathBuf) -> Self {
        let mut host = ProcessHost::new(entrypoint);
        let _ = host.start();
        Self {
            id,
            host,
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
