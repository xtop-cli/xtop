//! Layout help text.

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

Lists the embedded base Dashboard plus downloaded and user layouts. The
current layout is marked with an asterisk.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_AVAILABLE: &str = "\
xtop layout available - list the official layout catalog

Usage:
  xtop layout available

Fetches the catalog from the kernel repository (or XTOP_CATALOG_URL) and
prints every layout with its category, version, author, license and
installed state.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_SHOW: &str = "\
xtop layout show - show an installed layout

Usage:
  xtop layout show <layout>

Prints the source, optional path and metadata, followed by the JSONC source
when the layout is stored in the user layouts directory.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_CURRENT: &str = "\
xtop layout current - print the persisted layout

Usage:
  xtop layout current

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_SET: &str = "\
xtop layout set - persist the active layout

Usage:
  xtop layout set <layout>

The layout must be installed. Running TUI instances follow the change on the
next tick.

Options:
  -h, --help    Show this help and exit";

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

pub(crate) const LAYOUT_CHECK: &str = "\
xtop layout check - validate a layout file

Usage:
  xtop layout check <file.jsonc|file.json>

Runs the same parser used at runtime and reports structural validity. It
does not check whether widget ids resolve in the current kernel build.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYOUT_PATH: &str = "\
xtop layout path - print the user layouts directory

Usage:
  xtop layout path

Options:
  -h, --help    Show this help and exit";
