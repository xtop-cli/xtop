//! Theme inspection and selection help text.

pub(crate) const THEME_SHOW: &str = "\
xtop theme show - show an installed theme

Usage:
  xtop theme show <theme>

Prints the source, optional path and metadata, then the normalized theme
model as JSON (background, foreground and the 16-slot palette).

Options:
  -h, --help    Show this help and exit";

pub(crate) const THEME_CURRENT: &str = "\
xtop theme current - print the persisted theme

Usage:
  xtop theme current

Options:
  -h, --help    Show this help and exit";

pub(crate) const THEME_SET: &str = "\
xtop theme set - persist the active theme

Usage:
  xtop theme set <theme>

The theme must be installed. Running TUI instances follow the change on the
next tick.

Options:
  -h, --help    Show this help and exit";
