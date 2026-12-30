use super::model::{Asset, AssetKind, Catalog};

impl Catalog {
    pub fn find_matches(&self, query: &str) -> Vec<(AssetKind, &Asset)> {
        let needle = query.trim().to_ascii_lowercase();
        let mut matches = Vec::new();
        for asset in &self.themes {
            if asset.id.eq_ignore_ascii_case(&needle) || asset.name.eq_ignore_ascii_case(&needle) {
                matches.push((AssetKind::Theme, asset));
            }
        }
        for asset in &self.layouts {
            if asset.id.eq_ignore_ascii_case(&needle) || asset.name.eq_ignore_ascii_case(&needle) {
                matches.push((AssetKind::Layout, asset));
            }
        }
        matches
    }

    pub fn find_theme(&self, query: &str) -> Option<&Asset> {
        self.themes.iter().find(|asset| {
            asset.id.eq_ignore_ascii_case(query) || asset.name.eq_ignore_ascii_case(query)
        })
    }

    pub fn find_layout(&self, query: &str) -> Option<&Asset> {
        self.layouts.iter().find(|asset| {
            asset.id.eq_ignore_ascii_case(query) || asset.name.eq_ignore_ascii_case(query)
        })
    }

    pub fn assets(&self, kind: AssetKind) -> &[Asset] {
        match kind {
            AssetKind::Theme => &self.themes,
            AssetKind::Layout => &self.layouts,
        }
    }
}
