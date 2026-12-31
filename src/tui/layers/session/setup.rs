use xtop_layer_api::LayerDescription;

use crate::core::layers::{self, InstalledLayer, LayerSession};

pub(super) fn connect(
    installed: &InstalledLayer,
) -> Result<(LayerSession, LayerDescription), String> {
    let mut session = LayerSession::connect(installed)?;
    let description = match session.describe() {
        Ok(description) => description,
        Err(error) => {
            eprintln!(
                "[xtop] layer '{}' describe failed: {error}",
                installed.manifest.name
            );
            layers::from_manifest(&installed.manifest)
        }
    };
    Ok((session, description))
}
