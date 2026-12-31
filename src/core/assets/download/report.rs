use crate::core::assets::catalog::AssetKind;

/// Result of one asset download attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Installed,
    Updated,
    Skipped,
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct Report {
    pub kind: AssetKind,
    pub id: String,
    pub name: String,
    pub outcome: Outcome,
}
