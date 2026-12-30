use super::*;

#[test]
fn base_theme_parses_and_is_x() {
    let theme = crate::core::theme::parse_theme_source(base_theme_source())
        .expect("embedded x theme must parse");
    assert_eq!(theme.name, BASE_THEME_NAME);
}

#[test]
fn only_the_native_base_layout_is_embedded() {
    let layouts = base_layout_sources();
    assert_eq!(layouts.len(), 1);
    assert_eq!(layouts[0].0, BASE_LAYOUT_STEM);
    let parsed = crate::core::layout::parse_layout(base_layout_source())
        .expect("embedded base layout must parse");
    assert_eq!(parsed.name, BASE_LAYOUT_NAME);
    assert_eq!(
        parsed.root,
        crate::core::layout::LayoutNode::Widget {
            name: "base".into(),
            options: None,
        }
    );
}
