use serde::Deserialize;

/// Kind of catalog asset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetKind {
    Theme,
    Layout,
}

impl AssetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Layout => "layout",
        }
    }

    pub fn dir(self) -> std::path::PathBuf {
        match self {
            Self::Theme => super::super::themes_dir(),
            Self::Layout => super::super::layouts_dir(),
        }
    }
}

/// Parsed `catalog.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    pub catalog_version: String,
    pub generated: String,
    #[serde(default)]
    pub base: CatalogBase,
    #[serde(default)]
    pub themes: Vec<Asset>,
    #[serde(default)]
    pub layouts: Vec<Asset>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct CatalogBase {
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub layout: String,
}

/// One downloadable asset entry.
#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub category: Option<String>,
    pub version: String,
    pub author: String,
    pub license: String,
    pub file: String,
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub base: bool,
}
