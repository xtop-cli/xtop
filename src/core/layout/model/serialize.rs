use serde::ser::SerializeMap;
use serde::Serialize;

use super::tree::{Direction, LayoutArea, LayoutConstraint, LayoutDef, LayoutNode};

// Mirror serialization: `LayoutDef` serializes to the exact JSON shape the
// custom deserializer accepts (name/root, size as number|percent|"*", widget
// leaf or direction+areas split).

impl Serialize for LayoutArea {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        match &self.constraint {
            LayoutConstraint::Length(n) => {
                map.serialize_entry("size", n)?;
            }
            LayoutConstraint::Percentage(p) => {
                map.serialize_entry("size", &format!("{p}%"))?;
            }
            LayoutConstraint::Fill => {
                map.serialize_entry("size", "*")?;
            }
        }
        match &self.node {
            LayoutNode::Widget { name, options } => {
                map.serialize_entry("widget", name)?;
                // Only emitted when present: layouts without options
                // serialize byte-identically to the pre-DR-UX1 format.
                if let Some(options) = options {
                    map.serialize_entry("options", options)?;
                }
            }
            LayoutNode::Split { direction, areas } => {
                let dir = match direction {
                    Direction::Horizontal => "horizontal",
                    Direction::Vertical => "vertical",
                };
                map.serialize_entry("direction", dir)?;
                map.serialize_entry("areas", areas)?;
            }
        }
        map.end()
    }
}

impl Serialize for LayoutNode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        match self {
            LayoutNode::Widget { name, options } => {
                map.serialize_entry("widget", name)?;
                // Only emitted when present: layouts without options
                // serialize byte-identically to the pre-DR-UX1 format.
                if let Some(options) = options {
                    map.serialize_entry("options", options)?;
                }
            }
            LayoutNode::Split { direction, areas } => {
                let dir = match direction {
                    Direction::Horizontal => "horizontal",
                    Direction::Vertical => "vertical",
                };
                map.serialize_entry("direction", dir)?;
                map.serialize_entry("areas", areas)?;
            }
        }
        map.end()
    }
}

impl Serialize for LayoutDef {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("root", &self.root)?;
        map.end()
    }
}
