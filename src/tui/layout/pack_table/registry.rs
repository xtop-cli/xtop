use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use super::{Pack, PackRow, PACK_TABLE};
use crate::core::pack::WidgetRenderer;

static BASE_PACK: OnceLock<HashMap<&'static str, WidgetRenderer>> = OnceLock::new();

/// Registry of the native default pack: the `base` widget plus the bundled
/// Rust renderers for the historical layout names.
fn base_registry() -> HashMap<&'static str, WidgetRenderer> {
    let mut renderers = crate::tui::packs::registry();
    renderers.insert("base", Arc::new(crate::tui::base::render));
    renderers
}

/// The packs compiled into this binary, in [`PACK_TABLE`] order.
///
/// Each optional row is resolved by a compile-time arm below (one per pack
/// crate the kernel can link); rows whose feature is off in this build are
/// skipped. The base pack row is unconditional.
pub(crate) fn compiled_packs() -> &'static [Pack] {
    static PACKS: OnceLock<Vec<Pack>> = OnceLock::new();
    PACKS.get_or_init(|| {
        let mut v: Vec<Pack> = Vec::new();
        for row in PACK_TABLE {
            if row.feature == "default" {
                v.push(Pack {
                    name: row.label,
                    renderers: BASE_PACK.get_or_init(base_registry),
                });
            } else {
                push_optional_pack(&mut v, row);
            }
        }
        v
    })
}

/// Resolve one optional table row to its crate registry when the row's Cargo
/// feature is compiled in.
// The Vec is required by the cfg-gated `push` arms; with no optional pack
// compiled in the parameter would otherwise be a needless-`Vec` lint.
#[allow(unused_variables, clippy::ptr_arg, clippy::match_single_binding)]
fn push_optional_pack(v: &mut Vec<Pack>, row: &PackRow) {
    match row.feature {
        _ => {}
    }
}
