//! Theme download help text.

pub(crate) const THEME_DOWNLOAD: &str = "\
xtop theme download - install themes from the catalog

Usage:
  xtop theme download <theme>
  xtop theme download --all
  xtop theme download <theme|--all> --force

Arguments:
  <theme>       Theme id or display name from the catalog

Options:
  --all         Download every theme in the catalog
  --force       Replace an existing file
  -h, --help    Show this help and exit";
