use super::super::*;

#[test]
fn test_detect_effective_layout_large() {
    assert_eq!(
        detect_effective_layout(120, 40, LayoutMode::Dashboard),
        EffectiveLayout::Dashboard
    );
}

#[test]
fn test_detect_effective_layout_compact() {
    assert_eq!(
        detect_effective_layout(90, 30, LayoutMode::Dashboard),
        EffectiveLayout::Compact
    );
}

#[test]
fn test_detect_effective_layout_narrow() {
    assert_eq!(
        detect_effective_layout(70, 30, LayoutMode::Dashboard),
        EffectiveLayout::Vertical
    );
}

#[test]
fn test_detect_effective_layout_minimal() {
    assert_eq!(
        detect_effective_layout(50, 15, LayoutMode::Dashboard),
        EffectiveLayout::Minimal
    );
}

#[test]
fn test_detect_effective_layout_focus_respected() {
    assert_eq!(
        detect_effective_layout(80, 30, LayoutMode::CpuFocus),
        EffectiveLayout::CpuFocus
    );
    assert_eq!(
        detect_effective_layout(80, 30, LayoutMode::NetworkFocus),
        EffectiveLayout::NetworkFocus
    );
}

#[test]
fn test_detect_effective_layout_focus_downgrade() {
    assert_eq!(
        detect_effective_layout(50, 30, LayoutMode::CpuFocus),
        EffectiveLayout::Minimal
    );
}
