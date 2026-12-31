use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use xtop_layer_api::scene::Scene;
use xtop_layer_api::{
    AdminInfo, LayerDescription, LayerRequest, LayerResponse, Size, LAYER_KIND,
    LAYER_PROTOCOL_VERSION,
};

use super::super::super::theme;
use super::validate::validate_response;
use super::Backend;
use super::{timeout_for, LayerSession};
use crate::core::layers::RenderInput;

impl LayerSession {
    pub(super) fn send(&mut self, mut request: LayerRequest) -> Result<LayerResponse, String> {
        self.next_id = self.next_id.wrapping_add(1);
        request.id = self.next_id;
        request.layer = self.installed.manifest.name.clone();
        request.kind = LAYER_KIND.to_string();
        request.version = LAYER_PROTOCOL_VERSION;
        let limits = &self.installed.manifest.limits;
        let timeout = timeout_for(limits, request.operation);
        let value = match &mut self.backend {
            Backend::Native(layer) => layer.send(&request, timeout)?,
            Backend::Wasm(layer) => layer.send(&request, timeout)?,
        };
        let response: LayerResponse = serde_json::from_value(value)
            .map_err(|error| format!("invalid layer response: {error}"))?;
        if response.id != 0 && response.id != request.id {
            return Err(format!(
                "layer response id {} does not match request {}",
                response.id, request.id
            ));
        }
        if let Some(error) = response.error.clone() {
            return Err(error);
        }
        validate_response(&request, &response, limits)?;
        Ok(response)
    }

    /// Ask the layer for its dynamic description.
    pub(crate) fn describe(&mut self) -> Result<LayerDescription, String> {
        let manifest = self.installed.manifest.clone();
        let admin = AdminInfo {
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            description: manifest.description.clone(),
        };
        let response = self.send(LayerRequest::describe(manifest.name, Some(admin)))?;
        response
            .description
            .ok_or_else(|| "describe response has no description".to_string())
    }

    /// Render one scene for the current snapshot/state/size/config/theme.
    pub(crate) fn render(
        &mut self,
        input: RenderInput<'_>,
    ) -> Result<(Scene, Option<xtop_layer_api::LayerState>), String> {
        let request = LayerRequest::render(
            self.installed.manifest.name.clone(),
            input.snapshot.clone(),
            Size::new(input.size.0, input.size.1),
            input.state,
            input.config,
        )
        .with_theme(theme::to_layer_theme(input.theme));
        let mut request = request;
        request.tick = input.tick;
        request.unix_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0);
        let response = self.send(request)?;
        let scene = response
            .scene
            .ok_or_else(|| "render response has no scene".to_string())?;
        Ok((scene, response.state))
    }

    /// Run one layer command or declared action.
    pub(crate) fn command(
        &mut self,
        command: &str,
        args: Vec<String>,
        config: Value,
    ) -> Result<LayerResponse, String> {
        let mut request =
            LayerRequest::command(self.installed.manifest.name.clone(), command, args);
        request.config = config;
        self.send(request)
    }
}
