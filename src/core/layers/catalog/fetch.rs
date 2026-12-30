use crate::core::assets;

use super::index::LayerIndex;
use super::routes::CatalogIndex;

/// Default catalog URL for the `xtop-layers` organization.
pub(crate) const DEFAULT_CATALOG_URL: &str =
    "https://raw.githubusercontent.com/xtop-layers/catalog/main/index.json";

/// Catalog URL, overridable with `XTOP_LAYERS_CATALOG_URL` for mirrors/tests.
pub(crate) fn catalog_url() -> String {
    std::env::var("XTOP_LAYERS_CATALOG_URL").unwrap_or_else(|_| DEFAULT_CATALOG_URL.to_string())
}

/// Fetch and validate the central routing catalog.
pub(crate) fn fetch_catalog() -> anyhow::Result<CatalogIndex> {
    let bytes = assets::fetch_url(&catalog_url())?;
    let mut catalog: CatalogIndex = serde_json::from_slice(&bytes)
        .map_err(|error| anyhow::anyhow!("invalid layer catalog: {error}"))?;
    catalog
        .validate()
        .map_err(|error| anyhow::anyhow!("invalid layer catalog: {error}"))?;
    catalog.routes.sort_by_key(|route| route.priority);
    Ok(catalog)
}

/// Fetch and validate one repository `index.json`.
pub(crate) fn fetch_layer_index(url: &str) -> anyhow::Result<LayerIndex> {
    let bytes = assets::fetch_url(url)?;
    let index: LayerIndex = serde_json::from_slice(&bytes)
        .map_err(|error| anyhow::anyhow!("invalid layer index {url}: {error}"))?;
    index
        .validate()
        .map_err(|error| anyhow::anyhow!("invalid layer index {url}: {error}"))?;
    Ok(index)
}
