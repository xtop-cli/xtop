//! Catalog install/download branch for `xtop addon install|download`.

use crate::cli::help;
use crate::core::assets;

use super::super::download;
use super::install;

pub(super) fn catalog_install(sub: &str, args: &[String], help_text: &str) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help_text);
        return Ok(());
    }
    if sub == "install" && install::wants_flag_install(&args[3..]) {
        return install::cmd_addon(&args[3..], help_text);
    }
    let request = download::parse(&args[3..], help_text);
    let catalog = assets::fetch_catalog()?;
    let reports = assets::download_config(
        &catalog,
        request.all,
        request.query.as_deref(),
        request.force,
    )?;
    download::print_reports(&reports)
}
