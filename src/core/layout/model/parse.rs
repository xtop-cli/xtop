use serde::Deserialize;

use super::tree::{Direction, LayoutArea, LayoutConstraint, LayoutDef, LayoutNode};

// ---------------------------------------------------------------------------
// Deserialization helpers
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub(super) struct LayoutDefRaw {
    pub(super) name: String,
    pub(super) root: LayoutAreaRaw,
}

#[derive(Deserialize)]
pub(super) struct LayoutAreaRaw {
    #[serde(default)]
    pub(super) size: Option<SizeRaw>,
    pub(super) widget: Option<String>,
    pub(super) direction: Option<String>,
    #[serde(default)]
    pub(super) areas: Option<Vec<LayoutAreaRaw>>,
    /// Passthrough display options of a widget leaf (DR-UX1). Absent key and
    /// explicit `null` both deserialize to `None`; the model never
    /// interprets the content (renderers own the semantics), so unknown keys
    /// inside the object are preserved verbatim.
    #[serde(default)]
    pub(super) options: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum SizeRaw {
    Num(u16),
    Str(String),
}

impl TryFrom<LayoutAreaRaw> for LayoutArea {
    type Error = String;

    fn try_from(raw: LayoutAreaRaw) -> Result<Self, String> {
        let constraint = match raw.size {
            None => LayoutConstraint::Fill,
            Some(SizeRaw::Num(n)) => LayoutConstraint::Length(n),
            Some(SizeRaw::Str(s)) if s == "*" => LayoutConstraint::Fill,
            Some(SizeRaw::Str(s)) if s.ends_with('%') => {
                let pct = s
                    .trim_end_matches('%')
                    .parse::<u16>()
                    .map_err(|_| format!("invalid percentage: {s}"))?;
                LayoutConstraint::Percentage(pct)
            }
            Some(SizeRaw::Str(s)) => {
                return Err(format!("invalid size constraint: {s}"));
            }
        };

        let node = if let Some(name) = raw.widget {
            LayoutNode::Widget {
                name,
                options: raw.options,
            }
        } else if let Some(dir) = raw.direction {
            let direction = match dir.to_lowercase().as_str() {
                "horizontal" => Direction::Horizontal,
                "vertical" => Direction::Vertical,
                _ => return Err(format!("invalid direction: {dir}")),
            };
            let areas_raw = raw.areas.unwrap_or_default();
            let mut areas = Vec::with_capacity(areas_raw.len());
            for a in areas_raw {
                areas.push(a.try_into()?);
            }
            LayoutNode::Split { direction, areas }
        } else {
            return Err("layout area must have 'widget' or 'direction'".into());
        };

        Ok(LayoutArea { constraint, node })
    }
}

impl TryFrom<LayoutDefRaw> for LayoutDef {
    type Error = String;

    fn try_from(raw: LayoutDefRaw) -> Result<Self, String> {
        let area: LayoutArea = raw.root.try_into()?;
        Ok(LayoutDef {
            name: raw.name,
            root: area.node,
        })
    }
}
