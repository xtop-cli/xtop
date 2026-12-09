//! Unit tests for the widget-pack install helpers.

use super::pack_table::{ARM_INSTALL_MARKER, TABLE_INSTALL_MARKER};

#[test]
fn generated_table_row_matches_the_shipped_shape() {
    // The row a fresh install inserts is byte-shaped like the shipped
    // rows, so the file stays rustfmt-clean after the self-edit.
    let row =
        "    PackRow {\n        feature: \"widget-demo\",\n        label: \"demo\",\n    },\n";
    let table = "pub(crate) const PACK_TABLE: &[PackRow] = &[\n    PackRow {\n        feature: \"default\",\n        label: \"default\",\n    },\n    // (xtop widget install appends installed-pack rows above this line.)\n];\n";
    let edited = table.replacen(
        TABLE_INSTALL_MARKER,
        &format!("{row}{TABLE_INSTALL_MARKER}"),
        1,
    );
    assert!(edited.contains("feature: \"widget-demo\""));
    assert_eq!(edited.matches(TABLE_INSTALL_MARKER).count(), 1);
    // The row lands above the marker, before the closing `];`.
    let marker_at = edited.find(TABLE_INSTALL_MARKER).unwrap();
    assert!(edited[..marker_at].contains("widget-demo"));
    assert!(edited[marker_at..].contains("];"));
}

#[test]
fn generated_arm_is_self_contained_and_marker_stays() {
    let mut h = edit_helpers_fixture();
    let row =
        "    PackRow {\n        feature: \"widget-demo\",\n        label: \"demo\",\n    },\n"
            .to_string();
    let arm = "        #[cfg(feature = \"widget-demo\")]\n\
         \"widget-demo\" => {\n\
         \x20           static XTOP_WIDGET_DEMO_PACK: OnceLock<HashMap<&'static str, WidgetRenderer>> =\n\
         \x20               OnceLock::new();\n\
         \x20           v.push(Pack {\n\
         \x20               name: row.label,\n\
         \x20               renderers: XTOP_WIDGET_DEMO_PACK.get_or_init(xtop_widget_demo::registry),\n\
         \x20           });\n\
         \x20       },\n"
        .to_string();
    h = h.replacen(
        TABLE_INSTALL_MARKER,
        &format!("{row}{TABLE_INSTALL_MARKER}"),
        1,
    );
    h = h.replacen(ARM_INSTALL_MARKER, &format!("{arm}{ARM_INSTALL_MARKER}"), 1);
    // Both the row and the arm reference the same feature, and the arm
    // statics + registry reference survive in the text.
    assert_eq!(h.matches("feature: \"widget-demo\"").count(), 1);
    assert!(h.contains("XTOP_WIDGET_DEMO_PACK.get_or_init(xtop_widget_demo::registry)"));
    // Markers survive for repeated installs.
    assert!(h.contains(TABLE_INSTALL_MARKER));
    assert!(h.contains(ARM_INSTALL_MARKER));
}

/// A minimal pack_table.rs fixture with both markers present.
fn edit_helpers_fixture() -> String {
    "//! Pack catalog fixture.\nuse std::collections::HashMap;\nuse std::sync::OnceLock;\n\npub(crate) const PACK_TABLE: &[PackRow] = &[\n    PackRow {\n        feature: \"default\",\n        label: \"default\",\n    },\n    // (xtop widget install appends installed-pack rows above this line.)\n    PackRow {\n        feature: \"widget-blocks\",\n        label: \"blocks\",\n    },\n];\n\nfn push_optional_pack(v: &mut Vec<Pack>, row: &PackRow) {\n    match row.feature {\n        // (xtop widget install appends installed-pack arms above this line.)\n        #[cfg(feature = \"widget-blocks\")]\n        \"widget-blocks\" => v.push(Pack {\n            name: row.label,\n            renderers: BLOCKS_PACK.get_or_init(xtop_widget_blocks::registry),\n        }),\n        _ => {}\n    }\n}\n"
        .to_string()
}
