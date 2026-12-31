use serde::de::{self, MapAccess, Visitor};
use serde::Deserialize;
use std::fmt;

use super::theme::Theme;

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum Field {
    Name,
    Background,
    Foreground,
    Palette,
}

pub(super) struct ThemeVisitor;

impl<'de> Visitor<'de> for ThemeVisitor {
    type Value = Theme;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("struct Theme")
    }

    fn visit_map<V>(self, mut map: V) -> Result<Theme, V::Error>
    where
        V: MapAccess<'de>,
    {
        let mut name = None;
        let mut background: Option<String> = None;
        let mut foreground: Option<String> = None;
        let mut palette: Option<[String; 16]> = None;

        while let Some(key) = map.next_key::<Field>()? {
            match key {
                Field::Name => {
                    if name.is_some() {
                        return Err(de::Error::duplicate_field("name"));
                    }
                    name = Some(map.next_value::<String>()?);
                }
                Field::Background => {
                    if background.is_some() {
                        return Err(de::Error::duplicate_field("background"));
                    }
                    background = Some(map.next_value::<String>()?);
                }
                Field::Foreground => {
                    if foreground.is_some() {
                        return Err(de::Error::duplicate_field("foreground"));
                    }
                    foreground = Some(map.next_value::<String>()?);
                }
                Field::Palette => {
                    if palette.is_some() {
                        return Err(de::Error::duplicate_field("palette"));
                    }
                    palette = Some(map.next_value::<[String; 16]>()?);
                }
            }
        }

        let name = name.ok_or_else(|| de::Error::missing_field("name"))?;
        let palette_str = palette.ok_or_else(|| de::Error::missing_field("palette"))?;

        let mut palette = [[0u8; 3]; 16];
        for (i, hex) in palette_str.iter().enumerate() {
            palette[i] = crate::core::theme::hex_to_rgb_pub(hex);
        }

        // Legacy files (no explicit pair) anchor on slot 0 / slot 7.
        let background = match background {
            Some(hex) => crate::core::theme::hex_to_rgb_pub(&hex),
            None => palette[0],
        };
        let foreground = match foreground {
            Some(hex) => crate::core::theme::hex_to_rgb_pub(&hex),
            None => palette[7],
        };

        Ok(Theme {
            name,
            background,
            foreground,
            palette,
        })
    }
}
