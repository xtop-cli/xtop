use super::compiled_packs;
use crate::core::pack::WidgetRenderer;

/// The pack that owns the renderer for a widget name, or `None` when no
/// compiled pack provides it. `pack_label` is the user's chosen pack for the
/// name (from `style.pack_for`); when it does not resolve, the base pack is
/// the fallback, mirroring the pre-catalog precedence.
pub(crate) fn resolve_pack(
    pack_label: Option<&str>,
    name: &str,
) -> Option<&'static WidgetRenderer> {
    let packs = compiled_packs();
    if let Some(pack_name) = pack_label {
        if let Some(pack) = packs.iter().find(|p| p.name == pack_name) {
            if let Some(r) = pack.renderers.get(name) {
                return Some(r);
            }
        }
    }
    packs
        .iter()
        .find(|p| p.name == "default")
        .and_then(|p| p.renderers.get(name))
}
