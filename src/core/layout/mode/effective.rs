use super::layout_mode::LayoutMode;
use crate::core::layout::model::LayoutDef;

/// Which layout the user asked for, possibly degraded to fit the terminal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectiveLayout {
    Dashboard,
    /// Dashboard squeezed below 100x28 (same visual, less padding).
    Compact,
    Vertical,
    Horizontal,
    CpuFocus,
    MemoryFocus,
    NetworkFocus,
    ProcessFocus,
    /// Terminal too small for any regular layout: minimal renderer only.
    Minimal,
}

/// Find the index of a built-in mode inside a layout list by matching names.
/// Returns 0 when the mode has no counterpart in `defs` (e.g. all defaults
/// replaced by user layouts).
pub fn layout_index_from_mode(mode: LayoutMode, defs: &[LayoutDef]) -> usize {
    let label = mode.label();
    defs.iter().position(|d| d.name == label).unwrap_or(0)
}

/// Legacy inverse mapping for the first 7 palette slots. The kernel now
/// resolves layouts by name; this helper remains for API compatibility and
/// consumers that still keep mode-ordered lists.
pub fn mode_from_layout_index(index: usize) -> LayoutMode {
    match index {
        0 => LayoutMode::Dashboard,
        1 => LayoutMode::Vertical,
        2 => LayoutMode::Horizontal,
        3 => LayoutMode::CpuFocus,
        4 => LayoutMode::MemoryFocus,
        5 => LayoutMode::NetworkFocus,
        6 => LayoutMode::ProcessFocus,
        _ => LayoutMode::Dashboard,
    }
}

/// Map a layout name back to its mode; custom names fall back to `fallback`.
pub fn layout_mode_for_name(name: &str, fallback: LayoutMode) -> LayoutMode {
    LayoutMode::from_label(name).unwrap_or(fallback)
}

pub fn detect_effective_layout(width: u16, height: u16, user_mode: LayoutMode) -> EffectiveLayout {
    if width < 60 || height < 14 {
        return EffectiveLayout::Minimal;
    }
    match user_mode {
        LayoutMode::Dashboard => {
            if width < 80 {
                EffectiveLayout::Vertical
            } else if width < 100 || height < 28 {
                EffectiveLayout::Compact
            } else {
                EffectiveLayout::Dashboard
            }
        }
        LayoutMode::Vertical => EffectiveLayout::Vertical,
        LayoutMode::Horizontal => EffectiveLayout::Horizontal,
        LayoutMode::CpuFocus => EffectiveLayout::CpuFocus,
        LayoutMode::MemoryFocus => EffectiveLayout::MemoryFocus,
        LayoutMode::NetworkFocus => EffectiveLayout::NetworkFocus,
        LayoutMode::ProcessFocus => EffectiveLayout::ProcessFocus,
    }
}
