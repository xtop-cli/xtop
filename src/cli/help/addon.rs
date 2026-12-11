//! Installable addon help text.

pub(crate) const ADDON: &str = "\
xtop addon - manage catalog assets and installed runtime addons

Usage:
  xtop addon <command> [arguments]

Commands:
  list                    List installed themes, layouts and runtime addons
  available               List the official catalog
  install <name|--all>    Install a theme or layout (alias: download)
  install --source <path|git-url> [--force]
                          Build and install a source addon
  install --binary <url> --manifest <path|url> [--sha256 <hex>] [--force]
                          Install a precompiled addon
  download <name|--all>   Install a theme or layout
  inspect <id>            Show an addon manifest, path and declared actions
  actions [id]            List declared actions (all addons when no id)
  run <id> <action> [params]
                          Run one action on an installed addon
                          (alias: execute)
  remove <id>             Remove an installed runtime addon
  path [kind]             Print addon directories (plugin, effect, widget,
                          layout, theme, extension)

Options:
  --all                   Install every theme and layout in the catalog
  --force                 Replace existing files or addons
  -h, --help              Show this help and exit

Themes and layouts are catalog assets; plugin, effect, widget and extension
addons are runtime directories under the config root. Plugin and effect
addons run through the process_json_v1 host; widget addons run as wasm_v1
modules through the external xtop-wasm-host helper. Extension addons execute process
actions; server hosting is still pending. Effect addons answer `frame`
with an EffectPatch and are selected by the persisted `effect` config key.
Addons may declare actions in manifest.json for discovery:

  \"actions\": [\"ping\", {\"name\": \"summary\", \"description\": \"Show summary\"}]

The TUI exposes the same actions from the command bar (Ctrl+P or /).
The typed groups 'xtop plugin', 'xtop effect', 'xtop widget' and
'xtop extension' install, list and remove one addon kind at a time:

  xtop plugin install <path|git-url>
  xtop effect install --binary <url> --manifest <path|url>
  xtop widget list
  xtop extension remove <id>";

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

pub(crate) const ADDON_LIST: &str = "\
xtop addon list - list installed assets and runtime addons

Usage:
  xtop addon list

Prints themes and layouts, then the plugin, effect, widget and extension
addons installed under the config root.

Options:
  -h, --help    Show this help and exit";

pub(crate) const ADDON_AVAILABLE: &str = "\
xtop addon available - list the official catalog

Usage:
  xtop addon available

Fetches the catalog and prints every theme and layout with version, author,
license and installed state.

Options:
  -h, --help    Show this help and exit";

pub(crate) const ADDON_INSTALL: &str = "\
xtop addon install - install catalog assets or runtime addons

Usage:
  xtop addon install <name>
  xtop addon install --all
  xtop addon install <name|--all> --force
  xtop addon install --source <path|git-url> [--force]
  xtop addon install --binary <url> [--sha256 <hex>] --manifest <path|url> [--force]

Catalog names install a theme or layout. --source installs a local path or
git repository; a process addon with a Cargo.toml triggers
'cargo build --release', while a wasm_v1 widget builds with
'--target wasm32-unknown-unknown' and copies the produced module. --binary
downloads a precompiled process_json_v1 or wasm_v1 entrypoint and requires
a manifest.

Options:
  --all         Install every theme and layout in the catalog
  --source      Local addon directory or git URL to build and install
  --binary      URL or local path of a precompiled addon entrypoint
  --sha256      Expected SHA-256 of the downloaded binary
  --manifest    Manifest path or URL for --binary
  --force       Replace existing files or addons
  -h, --help    Show this help and exit";

pub(crate) const ADDON_DOWNLOAD: &str = "\
xtop addon download - install themes or layouts from the catalog

Usage:
  xtop addon download <name>
  xtop addon download --all
  xtop addon download <name|--all> --force

This is an alias for catalog installs; use 'xtop addon install --source' or
'--binary' for runtime addons.

Options:
  --all         Install every theme and layout in the catalog
  --force       Replace existing files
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

pub(crate) const ADDON_PATH: &str = "\
xtop addon path - print addon directories

Usage:
  xtop addon path [kind]

Kinds: plugin, effect, widget, layout, theme, extension. Without a kind,
prints every directory. Theme and layout paths keep their existing plural
names (themes/, layouts/).

Options:
  -h, --help    Show this help and exit";
