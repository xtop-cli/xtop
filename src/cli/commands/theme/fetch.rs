//! Theme catalog download path.

use crate::cli::help;
use crate::core::assets::{self, AssetKind};

use super::super::download;

pub(super) fn download_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::THEME_DOWNLOAD);
        return Ok(());
    }
    let request = download::parse(&args[3..], help::THEME_DOWNLOAD);
    let catalog = assets::fetch_catalog()?;
    let reports = assets::download_kind(
        &catalog,
        AssetKind::Theme,
        request.all,
        request.query.as_deref(),
        request.force,
    )?;
    download::print_reports(&reports)
}
