use xtop_layer_api::LayerManifest;

use super::command::layer_command_help;
use super::layer::layer_help;

/// Resolve a help request after a layer name (`xtop <layer> ... --help`).
pub(crate) fn layer_help_for_args(
    manifest: &LayerManifest,
    args: &[String],
) -> Result<String, String> {
    let mut path = Vec::new();
    for arg in args {
        if arg == "-h" || arg == "--help" {
            break;
        }
        if arg.starts_with('-') {
            continue;
        }
        path.push(arg.clone());
    }
    if path.is_empty() {
        return Ok(layer_help(manifest));
    }
    layer_command_help(manifest, &path)
}
