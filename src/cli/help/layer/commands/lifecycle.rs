//! Static help texts for layer lifecycle commands (English).

pub(crate) const LAYER: &str = "\
xtop layer - install and manage layers

Usage:
  xtop layer <command> [arguments]

Commands:
  install <name|path|url>  Install a layer (layer install --help)
  list                     List built-in and installed layers (layer list --help)
  use <name>               Select the active layer (layer use --help)
  remove <name>            Remove an installed layer (layer remove --help)
  info <name>              Show layer details (layer info --help)
  run <name>               Run a layer in the TUI (layer run --help)
  config <name> [options]  Show or update layer config (layer config --help)

Installed layers are also available directly as 'xtop <layer> [args]'.
Built-in 'system' uses the native pack and JSONC layouts.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYER_INSTALL: &str = "\
xtop layer install - install a layer package

Usage:
  xtop layer install <name|path|url> [options]

Sources:
  <name>        Resolve the layer in the xtop-layers catalog
  <path>        Local layer directory (built with cargo when Cargo.toml exists)
  <git-url>     Clone a layer repository and build it

Options:
  --repo <path|url>       Use this repository instead of catalog routing
  --binary <url>          Install a prebuilt binary (requires --manifest, --sha256)
  --manifest <path|url>   Layer manifest for --binary
  --sha256 <hex>          Expected SHA-256 of the prebuilt binary
  --force                 Replace an existing installation
  -h, --help              Show this help and exit

Without --binary the source is compiled with `cargo build --release` before
staging; --binary installs a prebuilt entrypoint instead. Installs into
~/.config/xtop/layers/<name>/. xtop itself is never recompiled.";

pub(crate) const LAYER_LIST: &str = "\
xtop layer list - list built-in and installed layers

Usage:
  xtop layer list

The active layer from config.json is marked with '*'.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYER_USE: &str = "\
xtop layer use - select the active layer

Usage:
  xtop layer use <name>

Persists config.json \"layer\" for new interactive sessions. Use 'system' to
return to the native pack and JSONC layouts.

Options:
  -h, --help    Show this help and exit";

pub(crate) const LAYER_REMOVE: &str = "\
xtop layer remove - remove an installed layer

Usage:
  xtop layer remove <name>

Deletes ~/.config/xtop/layers/<name>/ and selects 'system' if the removed
layer was active. The built-in 'system' layer cannot be removed.

Options:
  -h, --help    Show this help and exit";
