use std::collections::HashMap;

use crate::core::pack::WidgetRenderer;

/// One catalog row: `feature` gates the pack crate (`"default"` = always
/// on), `label` is the pack name used in the user config.
pub(crate) struct PackRow {
    pub(crate) feature: &'static str,
    pub(crate) label: &'static str,
}

/// Shipped packs in precedence order (the native base pack first; it is the
/// fallback for unknown pack choices). Optional rows are compile-time packs
/// wired by kernel developers; runtime widget addons are separate.
pub(crate) const PACK_TABLE: &[PackRow] = &[PackRow {
    feature: "default",
    label: "default",
}];

/// One compiled-in widget pack: the label from [`PACK_TABLE`] plus the
/// registry of renderers its crate exposes.
pub(crate) struct Pack {
    pub(super) name: &'static str,
    pub(super) renderers: &'static HashMap<&'static str, WidgetRenderer>,
}
