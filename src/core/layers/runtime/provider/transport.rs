use std::time::Duration;

use xtop_layer_api::{ProviderRequest, ProviderResponse};

use super::ProviderClient;
use crate::core::layers::runtime::line::LineProcess;

impl ProviderClient {
    /// Send one provider bridge request and wait for its response.
    pub(crate) fn request(
        &mut self,
        mut request: ProviderRequest,
        timeout: Duration,
    ) -> Result<ProviderResponse, String> {
        self.next_id = self.next_id.wrapping_add(1);
        request.id = self.next_id;
        let value = serde_json::to_value(&request).map_err(|error| error.to_string())?;
        let process = self.ensure()?;
        let raw = process.request(&value, timeout)?;
        let response: ProviderResponse = serde_json::from_value(raw)
            .map_err(|error| format!("invalid provider response: {error}"))?;
        if response.id != 0 && response.id != request.id {
            return Err(format!(
                "provider response id {} does not match request {}",
                response.id, request.id
            ));
        }
        if let Some(error) = response.error {
            return Err(error);
        }
        Ok(response)
    }
    pub(super) fn ensure(&mut self) -> Result<&mut LineProcess, String> {
        if !self.process.as_mut().is_some_and(LineProcess::is_alive) {
            self.process = None;
            let max_line = (self.layer.manifest.limits.output_kb as usize)
                .saturating_mul(1024)
                .max(4_194_304);
            let env = vec![
                ("XTOP_LAYER".to_string(), self.layer.manifest.name.clone()),
                (
                    "XTOP_VERSION".to_string(),
                    env!("CARGO_PKG_VERSION").to_string(),
                ),
            ];
            let process =
                LineProcess::spawn(&self.layer.entry, &[], &self.layer.dir, &env, max_line)?;
            self.process = Some(process);
        }
        Ok(self.process.as_mut().expect("process was just spawned"))
    }
}
