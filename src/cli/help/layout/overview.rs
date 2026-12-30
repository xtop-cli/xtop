//! Layout group, listing, catalog and path help text.

pub(crate) const LAYOUT: &str = "\
xtop layout - manage layouts

Usage:
  xtop layout <command> [arguments]

Commands:
  list                 List the effective installed layouts
  available            List layouts in the official catalog
  current              Print the persisted layout
  show <layout>        Show an installed layout and its JSONC source
  set <layout>         Persist the active layout
  download <layout|--all> [--force]
                       Install layouts from the catalog
  install <layout|--all> [--force]
                       Alias for download (kept for compatibility)
  check <file>         Validate a layout JSONC/JSON file
  path                 Print the user layouts directory

Options:
  -h, --help           Show this help and exit

Run 'xtop layout <command> --help' for command-specific help.";

pub(crate) const LAYOUT_LIST: &str = "\
xtop layout list - list the effective installed layouts

Usage:
  xtop layout list

Lists the embedded Base layout plus downloaded and user layouts. The
current layout is marked with an asterisk.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_AVAILABLE: &str = "\
xtop layout available - list the official layout catalog

Usage:
  xtop layout available

Fetches the official catalog from the xtop-cli/themes repository (or
XTOP_CATALOG_URL) and prints every layout with its category, version, author, license and
installed state.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_PATH: &str = "\
xtop layout path - print the user layouts directory

Usage:
  xtop layout path

Options:
  -h, --help    Show this help and exit";
