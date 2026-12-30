//! Layout catalog download path.

use crate::core::assets::{self, AssetKind};

use super::super::download;

pub(super) fn download_command(args: &[String], help_text: &str) -> anyhow::Result<()> {
    if crate::cli::help::wants_help(&args[3..]) {
        crate::cli::help::show(help_text);
        return Ok(());
    }
    let request = download::parse(&args[3..], help_text);
    let catalog = assets::fetch_catalog()?;
    let reports = assets::download_kind(
        &catalog,
        AssetKind::Layout,
        request.all,
        request.query.as_deref(),
        request.force,
    )?;
    download::print_reports(&reports)
}
