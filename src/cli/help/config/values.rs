//! Configuration value get, set, list and reset help text.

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
