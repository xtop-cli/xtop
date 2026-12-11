use serde::{Deserialize, Serialize};

/// Kind of addon; each kind owns one singular directory under the config root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddonKind {
    Plugin,
    Effect,
    Widget,
    Layout,
    Theme,
    Extension,
}

impl AddonKind {
    /// Singular directory name for this kind (`plugin`, `effect`, ...).
    pub fn dir_name(self) -> &'static str {
        match self {
            Self::Plugin => "plugin",
            Self::Effect => "effect",
            Self::Widget => "widget",
            Self::Layout => "layout",
            Self::Theme => "theme",
            Self::Extension => "extension",
        }
    }

    /// Wire/string value; currently identical to [`dir_name`](Self::dir_name).
    pub fn as_str(self) -> &'static str {
        self.dir_name()
    }
}
