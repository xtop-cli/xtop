//! Configuration and global config-creation help text.

pub(crate) const GEN_CONFIG: &str = "\
xtop --gen-config - create the base configuration files

Usage:
  xtop --gen-config

Creates config.json, themes/x.jsonc and layouts/dashboard.jsonc when they are
missing. Existing files are left untouched.

Options:
  -h, --help    Show this help and exit";

pub(crate) const CONFIG: &str = "\
xtop config - manage external assets and config paths

Usage:
  xtop config <command> [arguments]

Commands:
  download <name|--all> [--force]
                          Download themes or layouts from the catalog
  generate                Create config.json, the base theme and the base layout
  get <key.path>          Print a config value as JSON or text
  set <key.path> <value>  Update and validate a config value
  list                    Print the effective configuration as JSON
  reset --yes             Restore config.json to defaults
  path                    Print config, theme and layout directories

Options:
  -h, --help              Show this help and exit

Run 'xtop config <command> --help' for command-specific help.";

pub(crate) const CONFIG_DOWNLOAD: &str = "\
xtop config download - install themes or layouts from the catalog

Usage:
  xtop config download <name>
  xtop config download --all
  xtop config download <name|--all> --force

Arguments:
  <name>        Theme or layout id/display name from the catalog

Options:
  --all         Download every theme and layout in the catalog
  --force       Replace existing files
  -h, --help    Show this help and exit";

pub(crate) const CONFIG_GENERATE: &str = "\
xtop config generate - create the base configuration files

Usage:
  xtop config generate

Creates config.json, themes/x.jsonc and layouts/dashboard.jsonc when they are
missing. Existing files are left untouched.

Options:
  -h, --help    Show this help and exit";

pub(crate) const CONFIG_PATH: &str = "\
xtop config path - print configuration and asset paths

Usage:
  xtop config path

Prints the config directory, themes directory, layouts directory and the
installed-assets manifest path.

Options:
  -h, --help    Show this help and exit";

pub(crate) const CONFIG_GET: &str = "\
xtop config get - print a configuration value

Usage:
  xtop config get <key.path>

Reads the effective configuration and prints the selected value. Strings are
printed raw; objects and arrays are printed as pretty JSON.

Examples:
  xtop config get theme
  xtop config get alerts.cpu_high
  xtop config get keybindings.quit

Options:
  -h, --help    Show this help and exit";

pub(crate) const CONFIG_SET: &str = "\
xtop config set - update a configuration value

Usage:
  xtop config set <key.path> <value>

The value is parsed as JSON when possible, otherwise as a string. The
resulting configuration is validated against the schema before it is saved.

Examples:
  xtop config set theme tokio
  xtop config set update_interval_ms 500
  xtop config set alerts.cpu_high 80
  xtop config set keybindings.quit '[\"q\",\"ctrl+q\"]'

Options:
  -h, --help    Show this help and exit";

pub(crate) const CONFIG_LIST: &str = "\
xtop config list - print the effective configuration

Usage:
  xtop config list

Prints the merged configuration as pretty JSON.

Options:
  -h, --help    Show this help and exit";

pub(crate) const CONFIG_RESET: &str = "\
xtop config reset - restore config.json to defaults

Usage:
  xtop config reset --yes

Writes the default configuration, including the base theme and primary
layout selection. Requires --yes to avoid accidental data loss.

Options:
  --yes         Confirm the reset
  -h, --help    Show this help and exit";
