//! Static help texts for layer info/run/config commands (English).

pub(crate) const LAYER_INFO: &str = "\
xtop layer info - show layer metadata

Usage:
  xtop layer info <name> [--json]

Prints the manifest summary (commands, actions, config schema and state)
for a built-in or installed layer. Use --json for the raw manifest JSON.

Options:
  --json        Print the manifest as JSON
  -h, --help    Show this help and exit";

pub(crate) const LAYER_RUN: &str = "\
xtop layer run - run a layer in the TUI

Usage:
  xtop layer run <name>

Starts the interactive TUI with the given layer. 'system' runs the native
pack and layouts; 'xtop <layer>' with no arguments does the same for an
installed layer.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYER_CONFIG: &str = "\
xtop layer config - inspect or update a layer's config.json

Usage:
  xtop layer config <layer>                    Print effective config JSON
  xtop layer config <layer> get <key>          Print one key
  xtop layer config <layer> set <key> <value>  Set a key (JSON or string)
  xtop layer config <layer> reset              Remove stored config

Options:
  -h, --help    Show this help and exit";
