//! Execution of a parsed addon install request.

use crate::core::addons;
use xtop_addon_api::AddonKind;

use super::parse::parse;
use super::request::AddonInstall;

/// Install one parsed request, optionally requiring a manifest kind.
pub(crate) fn run(request: AddonInstall, expected_kind: Option<AddonKind>) -> anyhow::Result<()> {
    let report = match request {
        AddonInstall::Source { source, force } => {
            addons::install_source(&source, force, expected_kind)?
        }
        AddonInstall::Binary {
            url,
            sha256,
            manifest,
            force,
        } => addons::install_binary(
            &url,
            sha256.as_deref(),
            Some(&manifest),
            force,
            expected_kind,
        )?,
    };
    println!(
        "Installed {} addon '{}' ({}) into {}",
        report.kind.dir_name(),
        report.id,
        report.name,
        report.dir.display()
    );
    Ok(())
}

/// `xtop addon install` runtime-addon branch.
pub(crate) fn cmd_addon(args: &[String], help_text: &str) -> anyhow::Result<()> {
    run(parse(args, help_text, false), None)
}
