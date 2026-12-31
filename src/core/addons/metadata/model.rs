use serde::Deserialize;

/// One action an addon declares for discovery (CLI and TUI).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AddonAction {
    pub name: String,
    pub description: String,
    /// Optional default params passed to `execute`.
    pub params: String,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct ActionsDocument {
    #[serde(default)]
    pub(super) actions: Vec<RawAction>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum RawAction {
    Name(String),
    Detail {
        name: String,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        params: Option<String>,
    },
}
