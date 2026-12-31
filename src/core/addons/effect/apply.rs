//! Frame application for a runtime effect addon.

use std::time::Duration;

use ratatui::buffer::Buffer;
use xtop_addon_api::EffectPatch;

use crate::core::addons::frame;

use super::AddonEffect;

const FRAME_TIMEOUT: Duration = Duration::from_millis(200);
const MAX_FRAME_CELLS: usize = 20_000;

impl AddonEffect {
    /// Send this frame to the addon and apply its patch when it answers.
    pub(crate) fn apply(&mut self, buffer: &mut Buffer) {
        self.apply_frame(buffer, FRAME_TIMEOUT);
    }

    /// Test-only variant with an explicit timeout, so slow CI shells cannot
    /// turn a patch-application test into a timing test.
    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn apply_with_timeout(&mut self, buffer: &mut Buffer, timeout: Duration) {
        self.apply_frame(buffer, timeout);
    }

    fn apply_frame(&mut self, buffer: &mut Buffer, timeout: Duration) {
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
        let result = self.host.request_timeout("frame", params, timeout);
        match result {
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
