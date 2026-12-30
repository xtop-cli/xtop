use serde::de::{self, MapAccess, Visitor};
use serde::Deserialize;
use std::fmt;

use super::parse::{LayoutAreaRaw, LayoutDefRaw};
use super::tree::LayoutDef;

// Custom Deserialize for LayoutDef (handles jsonc-compatible parsing)
impl<'de> Deserialize<'de> for LayoutDef {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field {
            Name,
            Root,
        }

        struct LayoutVisitor;
        impl<'de> Visitor<'de> for LayoutVisitor {
            type Value = LayoutDef;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("struct LayoutDef")
            }

            fn visit_map<V>(self, mut map: V) -> Result<LayoutDef, V::Error>
            where
                V: MapAccess<'de>,
            {
                let mut raw = LayoutDefRaw {
                    name: String::new(),
                    root: LayoutAreaRaw {
                        size: None,
                        widget: None,
                        direction: None,
                        areas: None,
                        options: None,
                    },
                };
                let mut found_name = false;
                let mut found_root = false;

                while let Some(key) = map.next_key::<Field>()? {
                    match key {
                        Field::Name => {
                            raw.name = map.next_value::<String>()?;
                            found_name = true;
                        }
                        Field::Root => {
                            raw.root = map.next_value::<LayoutAreaRaw>()?;
                            found_root = true;
                        }
                    }
                }

                if !found_name {
                    return Err(de::Error::missing_field("name"));
                }
                if !found_root {
                    return Err(de::Error::missing_field("root"));
                }

                LayoutDef::try_from(raw).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_struct("LayoutDef", &["name", "root"], LayoutVisitor)
    }
}
