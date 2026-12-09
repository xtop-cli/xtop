//! Theme and global theme-flag help text.

pub(crate) const CHANGE_THEME: &str = "\
xtop --change-theme - change the active theme

Usage:
  xtop --change-theme <theme>

Persists the theme in config.json. Running TUI instances pick it up on the
next tick. The deprecated --ct alias is still accepted.

Arguments:
  <theme>       Installed theme name (for example: x, tokio, madrid)

Options:
  -h, --help    Show this help and exit";

pub(crate) const THEME: &str = "\
xtop theme - manage themes

Usage:
  xtop theme <command> [arguments]

Commands:
  list                 List installed themes
  available            List themes in the official catalog
  current              Print the persisted theme
  show <theme>         Show an installed theme and its palette
  set <theme>          Persist the active theme
  download <theme|--all> [--force]
                       Install themes from the catalog
  path                 Print the user themes directory

Options:
  -h, --help           Show this help and exit

Run 'xtop theme <command> --help' for command-specific help.";

pub(crate) const THEME_LIST: &str = "\
xtop theme list - list installed themes

Usage:
  xtop theme list

Lists the built-in base theme, downloaded themes and user JSONC files, with
version, author and license metadata when the theme was installed by xtop.

Options:
  -h, --help    Show this help and exit";

pub(crate) const THEME_AVAILABLE: &str = "\
xtop theme available - list the official theme catalog

Usage:
  xtop theme available

Fetches the catalog from the kernel repository (or XTOP_CATALOG_URL) and
prints every theme with its version, author, license and installed state.

Options:
  -h, --help    Show this help and exit";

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

pub(crate) const THEME_PATH: &str = "\
xtop theme path - print the user themes directory

Usage:
  xtop theme path

Options:
  -h, --help    Show this help and exit";
