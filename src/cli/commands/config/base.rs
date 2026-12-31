//! Base config, theme and layout generation.

use crate::core::assets;

/// Create the base config, theme and layout. Shared with `--gen-config`.
pub fn generate_base_config() -> anyhow::Result<()> {
    for seeded in assets::generate_base_config()? {
        let state = if seeded.created { "Created" } else { "Exists " };
        println!("{state} {}", seeded.path.display());
    }
    Ok(())
}
