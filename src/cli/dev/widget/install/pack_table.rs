//! Pack-catalog edits for widget-pack installs.

use std::fs;

use super::super::pack_table_path;

/// Anchor comments the installer inserts rows/arms next to. The exact same
/// single-line comments live in `src/tui/layout/pack_table.rs`; keep the two
/// texts in sync (the pack-table module doc names this file as the owner —
/// the marker text deliberately never appears inside a string constant in
/// pack_table.rs itself, so a self-edit can never mangle its own anchor).
pub(super) const TABLE_INSTALL_MARKER: &str =
    "// (xtop widget install appends installed-pack rows above this line.)";
pub(super) const ARM_INSTALL_MARKER: &str =
    "// (xtop widget install appends installed-pack arms above this line.)";

/// Edit `src/tui/layout/pack_table.rs`: one `PACK_TABLE` row at the table
/// marker and one cfg-gated match arm (carrying its registry static) at the
/// arm marker. Both insertions are text-identical in shape to the shipped
/// rows/arms, so the file stays rustfmt-clean.
pub(super) fn edit_pack_table(label: &str, feature: &str, crate_ident: &str) -> anyhow::Result<()> {
    let path = pack_table_path();
    let content = fs::read_to_string(&path)?;
    if content.contains(&format!("feature: \"{feature}\"")) {
        println!("{feature} is already in the pack table.");
        return Ok(());
    }

    // The generated text is rustfmt-canonical (verified by the e2e gate):
    // rows and arms are inserted directly above their anchor comment, and
    // the anchor is rewritten with its canonical indentation.
    let row = format!(
        "    PackRow {{\n        feature: \"{feature}\",\n        label: \"{label}\",\n    }},\n"
    );
    let arm = format!(
        "        #[cfg(feature = \"{feature}\")]\n\
         \x20       \"{feature}\" => {{\n\
         \x20           static {crate_ident}_PACK: OnceLock<HashMap<&'static str, WidgetRenderer>> =\n\
         \x20               OnceLock::new();\n\
         \x20           v.push(Pack {{\n\
         \x20               name: row.label,\n\
         \x20               renderers: {crate_ident}_PACK.get_or_init({crate_ident}::registry),\n\
         \x20           }});\n\
         \x20       }}\n"
    );

    if !content.contains(TABLE_INSTALL_MARKER) || !content.contains(ARM_INSTALL_MARKER) {
        anyhow::bail!(
            "pack table markers not found in {}; refusing to edit a file I do not recognize",
            path.display()
        );
    }
    let mut new_content = content;
    // The anchors are replaced *with their canonical line indentation* (the
    // marker line is matched including the indent, so the inserted text is
    // not pushed right by the surrounding source indentation).
    new_content = new_content.replacen(
        &format!("    {TABLE_INSTALL_MARKER}"),
        &format!("{row}    {TABLE_INSTALL_MARKER}"),
        1,
    );
    new_content = new_content.replacen(
        &format!("        {ARM_INSTALL_MARKER}"),
        &format!("{arm}        {ARM_INSTALL_MARKER}"),
        1,
    );
    fs::write(&path, new_content)?;
    Ok(())
}
