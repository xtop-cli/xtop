use serde::de::Deserializer;
use serde::Deserialize;

use super::theme::Theme;
use super::visitor::ThemeVisitor;

// Custom deserializer that reads palette as [String; 16] (hex) and converts to [[u8; 3]; 16].
// `background`/`foreground` are optional: absent keys (legacy files) fall back
// to palette[0]/palette[7] once the palette has been parsed.
impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_struct(
            "Theme",
            &["name", "background", "foreground", "palette"],
            ThemeVisitor,
        )
    }
}
