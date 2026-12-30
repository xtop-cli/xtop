//! Layout download and install help text.

pub(crate) const LAYOUT_DOWNLOAD: &str = "\
xtop layout download - install layouts from the catalog

Usage:
  xtop layout download <layout>
  xtop layout download --all
  xtop layout download <layout|--all> --force

Arguments:
  <layout>      Layout id or display name from the catalog

Options:
  --all         Download every layout in the catalog
  --force       Replace an existing file
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_INSTALL: &str = "\
xtop layout install - install layouts from the catalog

Usage:
  xtop layout install <layout>
  xtop layout install --all
  xtop layout install <layout|--all> --force

This is an alias for 'xtop layout download'. It installs layouts from the
official catalog, not only from the community folder.

Options:
  --all         Download every layout in the catalog
  --force       Replace an existing file
  -h, --help    Show this help and exit";
