/// Split direction of a container.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

/// Size constraint of an area inside a split.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutConstraint {
    /// Fixed number of terminal rows/columns.
    Length(u16),
    /// Percentage of the parent container.
    Percentage(u16),
    /// Fill the remaining space.
    Fill,
}

/// One child of a split: a constraint plus the node it contains.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutArea {
    pub constraint: LayoutConstraint,
    pub node: LayoutNode,
}

/// A node of the layout tree: either a nested split or a widget leaf.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutNode {
    Split {
        direction: Direction,
        areas: Vec<LayoutArea>,
    },
    Widget {
        name: String,
        /// Optional per-widget display options (DR-UX1): an opaque JSON
        /// object passed through verbatim to the widget renderer (see the
        /// widget-api contract). `None` when the layout has no `options`
        /// key on this node — renderers then use their default behavior.
        options: Option<serde_json::Value>,
    },
}

/// A named, user-visible layout definition (a full tree).
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutDef {
    pub name: String,
    pub root: LayoutNode,
}
