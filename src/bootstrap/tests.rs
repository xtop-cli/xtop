//! Bootstrap tests.

use crate::core::layout::LayoutNode;

#[test]
fn base_layout_defs_keep_exactly_the_native_base_widget() {
    let defs = super::base_layout_defs();
    assert_eq!(defs.len(), 1);
    assert_eq!(defs[0].name, "Base");
    assert_eq!(
        defs[0].root,
        LayoutNode::Widget {
            name: "base".into(),
            options: None,
        }
    );
}
