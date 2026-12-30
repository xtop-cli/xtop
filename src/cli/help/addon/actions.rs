//! Addon inspect, actions and removal help text.

pub(crate) const ADDON_INSPECT: &str = "xtop addon inspect - show one installed addon

Usage:
  xtop addon inspect <id>

Prints the manifest fields, install path, entrypoint and declared actions.

Options:
  -h, --help    Show this help and exit";

pub(crate) const ADDON_ACTIONS: &str = "xtop addon actions - list declared addon actions

Usage:
  xtop addon actions [id]

Without an id, lists the actions of every installed plugin, effect, widget
and extension addon. Addons declare actions with an optional `actions` array
in manifest.json.

Options:
  -h, --help    Show this help and exit";

pub(crate) const ADDON_EXECUTE: &str = "\
xtop addon execute - run an addon action

Usage:
  xtop addon execute <id> <action> [params]
  xtop addon run <id> <action> [params]

Runs one action on an installed plugin, wasm_v1 widget or extension addon
and prints the result. params is passed as a raw string. `run` is the
friendly alias; both forms are identical.

Options:
  -h, --help    Show this help and exit";

pub(crate) const ADDON_REMOVE: &str = "\
xtop addon remove - remove an installed runtime addon

Usage:
  xtop addon remove <id>

Searches the plugin, effect, widget and extension addon kinds and removes
the matching addon directories.

Options:
  -h, --help    Show this help and exit";
