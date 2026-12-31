//! Layout inspection and selection help text.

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
