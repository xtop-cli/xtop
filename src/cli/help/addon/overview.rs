//! Addon group, catalog and directory help text.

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

pub(crate) const ADDON_PATH: &str = "\
xtop addon path - print addon directories

Usage:
  xtop addon path [kind]

Kinds: plugin, effect, widget, layout, theme, extension. Without a kind,
prints every directory. Theme and layout paths keep their existing plural
names (themes/, layouts/).

Options:
  -h, --help    Show this help and exit";
