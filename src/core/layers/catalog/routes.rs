use serde::{Deserialize, Serialize};

/// Central routing catalog (`xtop-layers/catalog/index.json`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct CatalogIndex {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub catalog_version: String,
    #[serde(default)]
    pub routes: Vec<CatalogRoute>,
}

impl CatalogIndex {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported layer catalog schema_version {} (expected 1)",
                self.schema_version
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for route in &self.routes {
            if route.category.trim().is_empty() {
                return Err("catalog route category must not be empty".to_string());
            }
            if !seen.insert(route.category.clone()) {
                return Err(format!("duplicate catalog route '{}'", route.category));
            }
            if route.repo.trim().is_empty() || route.index.trim().is_empty() {
                return Err(format!(
                    "catalog route '{}' needs repo and index URLs",
                    route.category
                ));
            }
        }
        Ok(())
    }
}

/// One routing entry pointing at a layer repository index.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct CatalogRoute {
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub priority: u32,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub index: String,
}

fn default_schema() -> u32 {
    1
}
