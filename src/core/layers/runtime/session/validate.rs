use xtop_layer_api::{LayerLimits, LayerOperation, LayerRequest, LayerResponse};

pub(super) fn validate_response(
    request: &LayerRequest,
    response: &LayerResponse,
    limits: &LayerLimits,
) -> Result<(), String> {
    if let Some(scene) = &response.scene {
        scene.validate(limits.max_scene_nodes, limits.max_draw_ops)?;
    }
    if request.operation == LayerOperation::Command {
        let max = (limits.output_kb as usize).saturating_mul(1024);
        if response.stdout.len() > max {
            return Err(format!(
                "command output exceeds {} KiB limit",
                limits.output_kb
            ));
        }
    }
    Ok(())
}
