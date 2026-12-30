use std::collections::HashSet;

use super::model::{AssetKind, Catalog};
use super::validation::validate_asset;

impl Catalog {
    pub fn parse(bytes: &[u8]) -> anyhow::Result<Self> {
        let catalog: Self = serde_json::from_slice(bytes)
            .map_err(|error| anyhow::anyhow!("invalid catalog JSON: {error}"))?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        if self.schema != 1 {
            anyhow::bail!(
                "unsupported catalog schema {} (this build supports schema 1)",
                self.schema
            );
        }
        if self.catalog_version.trim().is_empty() {
            anyhow::bail!("catalog_version must not be empty");
        }
        if self.generated.trim().is_empty() {
            anyhow::bail!("catalog generated date must not be empty");
        }
        let mut ids = HashSet::new();
        for (kind, assets) in [
            (AssetKind::Theme, &self.themes),
            (AssetKind::Layout, &self.layouts),
        ] {
            for asset in assets {
                validate_asset(kind, asset)?;
                let key = format!("{}:{}", kind.as_str(), asset.id.to_ascii_lowercase());
                if !ids.insert(key) {
                    anyhow::bail!("duplicate {} id '{}' in catalog", kind.as_str(), asset.id);
                }
            }
        }
        if !self.base.theme.is_empty() && self.find_theme(&self.base.theme).is_none() {
            anyhow::bail!("catalog base theme '{}' is missing", self.base.theme);
        }
        if !self.base.layout.is_empty() && self.find_layout(&self.base.layout).is_none() {
            anyhow::bail!("catalog base layout '{}' is missing", self.base.layout);
        }
        Ok(())
    }
}
