//! Native persistent layer process host.

use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use xtop_layer_api::LayerRequest;

use super::line::LineProcess;
use crate::core::layers::InstalledLayer;

pub(crate) struct NativeLayer {
    name: String,
    dir: PathBuf,
    entry: PathBuf,
    max_line: usize,
    process: Option<LineProcess>,
}

impl NativeLayer {
    pub(crate) fn new(installed: &InstalledLayer) -> Self {
        let max_line = (installed.manifest.limits.output_kb as usize)
            .saturating_mul(1024)
            .max(1_048_576);
        Self {
            name: installed.manifest.name.clone(),
            dir: installed.dir.clone(),
            entry: installed.entry.clone(),
            max_line,
            process: None,
        }
    }

    fn ensure(&mut self, operation: &str) -> Result<&mut LineProcess, String> {
        if !self.process.as_mut().is_some_and(LineProcess::is_alive) {
            self.process = None;
            let env = vec![
                ("XTOP_LAYER".to_string(), self.name.clone()),
                ("XTOP_LAYER_OPERATION".to_string(), operation.to_string()),
                (
                    "XTOP_VERSION".to_string(),
                    env!("CARGO_PKG_VERSION").to_string(),
                ),
            ];
            let process = LineProcess::spawn(&self.entry, &[], &self.dir, &env, self.max_line)?;
            self.process = Some(process);
        }
        Ok(self.process.as_mut().expect("process was just spawned"))
    }

    pub(crate) fn send(
        &mut self,
        request: &LayerRequest,
        timeout: Duration,
    ) -> Result<Value, String> {
        let value = serde_json::to_value(request).map_err(|error| error.to_string())?;
        let operation = request.operation.as_str();
        let process = self.ensure(operation)?;
        process.request(&value, timeout)
    }

    pub(crate) fn kill(&mut self) {
        self.process = None;
    }
}
