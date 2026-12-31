use anyhow::{bail, Result};

use super::super::catalog::{fetch_catalog, fetch_layer_index};

/// Resolved catalog entry for one layer name.
pub(crate) struct CatalogEntry {
    pub repo: String,
    pub path: String,
}

/// Search routed repository indexes in priority order for `name`.
pub(crate) fn resolve_catalog_entry(name: &str) -> Result<CatalogEntry> {
    let catalog = fetch_catalog()?;
    let mut searched = Vec::new();
    for route in &catalog.routes {
        let index = match fetch_layer_index(&route.index) {
            Ok(index) => index,
            Err(error) => {
                eprintln!(
                    "[xtop] warning: skipping layer route '{}': {error}",
                    route.category
                );
                continue;
            }
        };
        searched.push(route.category.clone());
        for entry in &index.entries {
            if entry.name != name {
                continue;
            }
            let repo = entry.source.clone().unwrap_or_else(|| route.repo.clone());
            if repo.trim().is_empty() {
                bail!("layer '{name}' route '{}' has no repo URL", route.category);
            }
            return Ok(CatalogEntry {
                repo,
                path: entry.path.clone(),
            });
        }
    }
    bail!(
        "layer '{name}' was not found in the catalog (searched: {})",
        if searched.is_empty() {
            "no reachable routes".to_string()
        } else {
            searched.join(", ")
        }
    )
}
