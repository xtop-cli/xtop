# Command reference

This document lists every command, argument and option exposed by the
`xtop` binary. The interactive TUI is the default mode; the management
commands configure themes, layouts and runtime addons.

Help is layered:

- `xtop --help` (or `xtop -h`) lists the top-level commands and groups.
- `xtop <group> --help` lists the commands in one group.
- `xtop <group> <command> --help` lists the arguments and notes for one
  command; `xtop status <section> --help` documents one status section.
- `xtop --change-theme --help` and `xtop --gen-config --help` document the
  global flags.

Help output is written to stdout and exits with status 0. Usage errors are
written to stderr and exit with status 2. Runtime failures exit with status
1.

## Global usage

```
xtop
xtop <command> [arguments]
xtop --change-theme <theme>
xtop --gen-config
xtop --version
xtop --help
```

Running `xtop` with no arguments starts the TUI. An unrecognized
positional command also starts the TUI; this preserves the original entry
behavior. Unknown flags are usage errors (exit status 2) and never open the
TUI. There are no per-metric top-level flags such as `--cpu`, `--ram` or
`--disk`; use `xtop status`, `xtop processes` and `xtop watch` for metric
state.

### Global options

| Option | Description |
| --- | --- |
| `--change-theme <theme>` | Change the active theme and persist it to `config.json`. Running instances pick up the change on the next tick. `--ct` remains accepted as a deprecated alias. |
| `--gen-config` | Create `config.json`, `themes/x.jsonc` and `layouts/base.jsonc` when missing. |
| `-V`, `--version` | Print the package version and exit. |
| `-h`, `--help` | Print global help and exit. |

## Commands

| Command | Description |
| --- | --- |
| `xtop` | Start the interactive TUI system monitor. |
| `xtop status [section] [--json]` | Print a snapshot or one section; see [`xtop status`](#xtop-status). |
| `xtop processes [options]` | Print a sortable, filterable process list. |
| `xtop watch [options]` | Print periodic system snapshots. |
| `xtop hardware [--json]` | Print the hardware inventory (BIOS, RAM, PCI/USB, sensors...). |
| `xtop connections [--json]` | List open TCP/UDP/Unix sockets. |
| `xtop info [--json]` | Show build, path and tool information. |
| `xtop doctor [--json]` | Diagnose the local installation. |
| `xtop completions <shell>` | Print bash, zsh, fish or PowerShell completions. |
| `xtop update [options]` | Update through the detected installation medium. |
| `xtop theme ...` | Manage themes; run `xtop theme --help`. |
| `xtop layout ...` | Manage layouts; run `xtop layout --help`. |
| `xtop addon ...` | Manage catalog assets and runtime addons; run `xtop addon --help`. |
| `xtop config ...` | Manage configuration and paths; run `xtop config --help`. |
| `xtop plugin ...` | Install and manage plugin addons; run `xtop plugin --help`. |
| `xtop effect ...` | Install and manage effect addons; run `xtop effect --help`. |
| `xtop widget ...` | Install and manage widget addons; run `xtop widget --help`. |
| `xtop extension ...` | Install and manage extension addons; run `xtop extension --help`. |

The table lists the top-level commands only; each group prints its own
leaves with `xtop <group> --help`. Group aliases: `xtop themes` is
`xtop theme`, `xtop layouts` is `xtop layout`, and `xtop addons` is
`xtop addon`.

## TUI

```
xtop
```

Starts the interactive system monitor. Keybindings, layouts, fullscreen
mode, the command bar and process filtering are documented in
[usage.md](usage.md). The TUI requires stdin and stdout to be TTYs; a
redirected invocation exits with a clear error instead of emitting terminal
escape sequences.

## Headless monitoring

These commands do not start the TUI and are intended for scripts, terminals
without a full-screen session and quick checks.

### `xtop status`

```
xtop status [section] [--json]
```

Without a section, prints the complete snapshot: CPU, memory (RAM), swap,
load, uptime, disks, disk I/O, network interfaces, batteries and GPUs. The sampler
takes two samples with a short pause so CPU and rate values are meaningful
in the first output.

Each section is a quick query for one part of the state:

| Section | Reports | JSON key |
| --- | --- | --- |
| `summary` | Complete snapshot (default) | all keys |
| `host` | Hostname, OS, kernel, desktop, shell and CPU model | `host` |
| `cpu` | Aggregate usage/temperature and per-core details | `cpu` |
| `memory` | RAM total, used, available, free and percentage | `memory` |
| `swap` | Swap total, used, free and percentage | `swap` |
| `load` | One, five and fifteen minute load averages | `load` |
| `uptime` | System uptime | `uptime_seconds` |
| `disks` | Mount points, filesystems, space, kind, inodes and SMART health | `disks` |
| `disk-io` | Per-device read/write totals and rates | `disk_io` |
| `network` | Interfaces with RX/TX rates, IPs, MAC and wireless SSID/signal | `networks` |
| `battery` | Batteries with charge percentage and state | `batteries` |
| `gpu` | GPUs with usage, temperature and memory | `gpus` |
| `routes` | System routes (IPv4/IPv6) | `routes` |
| `dns` | Configured DNS servers | `dns_servers` |

Aliases: `mem`/`ram` for `memory`, `disk_io`/`io` for `disk-io`, `net` for
`network`, `route` for `routes`, `batteries` for `battery`, `gpus` for
`gpu`, and `all` for `summary`.

`--json` prints one machine-readable object with schema version 1. With a
section, the object keeps `schema`, `kind` and only that section's key; for
example `xtop status memory --json` returns `memory`.

The JSON also carries the sinf extended details when available: memory
`buffers`/`cached`/`shared`/`slab` and PSI pressure; disk `kind`, inodes,
`health` (SMART) and `partitions`; network `mac` and `wireless`; and
top-level `routes`/`dns_servers`.

For the process list use `xtop processes`; it has its own sorting, filtering
and JSON options.

### `xtop processes`

```
xtop processes [--json] [--sort cpu|memory|mem|pid|name] [--asc|--desc]
               [--limit N] [--filter TEXT]
```

Prints a process table. CPU and memory are sampled over a short interval.
The default sort is CPU descending and the default limit is 20; `--limit 0`
prints every process in the snapshot. `--filter` matches process names.
`mem` is accepted as an alias for `memory`. `--json` omits the process
environment and full argv but includes the sinf extended details for the
kept processes when available: I/O bytes and syscalls, priority/nice,
affinity, security context, cgroup memory limits, TCP RX/TX, thread kind,
open-file list and namespaces.

### `xtop watch`

```
xtop watch [--json|--jsonl] [--interval MS] [--count N]
```

Repeats the status snapshot. The default interval is 1000 ms; values below
100 ms are clamped. Without `--count`, the command runs until it is
interrupted. `--jsonl` (and `--json`) prints one compact JSON object per
sample.

### `xtop hardware`

```
xtop hardware [--json]
```

Prints the sinf hardware inventory: BIOS/board/chassis, RAM modules, PCI
and USB devices, batteries, sensors, displays, storage devices and network
hardware (including bus type and wireless capability). `--json` emits the
serialized inventory; fields the platform or permissions do not expose stay
empty.

### `xtop connections`

```
xtop connections [--json]
```

Lists the open TCP/UDP/Unix sockets with protocol, local/remote endpoint,
state, socket inode and owning uid. Per-process TCP byte accounting lives in
`xtop processes --json` instead.

## Current state inspection

`xtop status` is the one-shot view of the current host state; the
[status section table](#xtop-status) above is the metric map. Use the
section commands for quick answers: `xtop status memory`, `xtop status cpu`,
`xtop status disk-io`, and so on. There is no separate top-level `--ram`
flag.

The rest of the state is available from these commands:

| Command | Current state reported |
| --- | --- |
| `xtop processes [--json]` | Process table; JSON includes `pid`, `name`, `cpu_percent`, `memory_bytes`, `user_id`, `state`, `cmd`, `exe_path`, `parent_pid`, `start_time_epoch`, `run_time_seconds`, `thread_count`, `open_files`, `session_id` and the sinf extended process details. |
| `xtop hardware [--json]` | Hardware inventory: firmware, RAM modules, PCI/USB, batteries, sensors, displays, storage and network devices. |
| `xtop connections [--json]` | Open TCP/UDP/Unix sockets with endpoints, state, inode and uid. |
| `xtop watch [--jsonl]` | Repeated snapshots for live monitoring or streaming into another tool. |
| `xtop info [--json]` | Build, enabled features, config/asset paths, local asset counts and tool availability. |
| `xtop doctor [--json]` | Installation diagnostics: directory writability, config/manifest parsing, base assets, catalog and external tools. |
| `xtop config list` | Effective persisted configuration. |
| `xtop config path` | Config, themes, layouts and installed-assets paths. |
| `xtop theme current` / `xtop layout current` | Active theme and layout. |
| `xtop addon list` / `xtop plugin list` / `xtop effect list` / `xtop widget list` / `xtop extension list` | Installed assets and runtime addons, or one runtime addon kind. |

For scripting, combine the section output with your JSON tool of choice:

```sh
xtop status memory
xtop status memory --json
xtop status cpu --json
xtop processes --json --sort memory --limit 10
xtop watch --jsonl --count 1
```

See [core.md](core.md) for the snapshot model, providers and platform
coverage behind these commands.

## Diagnostics

### `xtop info`

```
xtop info [--json]
```

Prints the version, target, enabled features, config/asset paths, local
asset-file counts and whether `curl`, `git` and `cargo` are available.

### `xtop doctor`

```
xtop doctor [--json]
```

Checks config-directory writability, `config.json` and `assets.json`
parsing, the base theme/layout files, the catalog URL and external tools.
Warnings do not fail; failed checks exit with status 1.

## Shell completions

```
xtop completions <bash|zsh|fish|powershell|pwsh>
```

Prints a completion script to stdout. `pwsh` is an alias for `powershell`.
Source the script from the shell startup file or install it in the shell's
completion directory.

## Themes

```
xtop theme <command> [arguments]
```

Themes are JSONC files with an explicit background/foreground pair and a
16-slot palette. Only the base `x` theme is embedded in the binary. Every
other theme is external and is installed from the official catalog into
`$XDG_CONFIG_HOME/xtop/themes` (Linux), the Application Support directory
(macOS) or AppData (Windows).

### `xtop theme list`

```
xtop theme list
```

Lists the base theme, downloaded themes and user JSONC files. Downloaded
themes show their version, author and license from the local
`assets.json` manifest.

### `xtop theme available`

```
xtop theme available
```

Fetches the official catalog and lists every theme with its id, display
name, version, author, license and installed state. The catalog source can
be overridden with `XTOP_CATALOG_URL`.

### `xtop theme current`

```
xtop theme current
```

Prints the theme persisted in `config.json`.

### `xtop theme show`

```
xtop theme show <theme>
```

Prints source, optional path and version/author/license metadata, followed by
the normalized theme model as JSON.

### `xtop theme set`

```
xtop theme set <theme>
```

Persists the selected theme. The theme must be installed; `xtop theme
download <theme>` installs it first. Running TUI instances follow the
change on the next tick.

### `xtop theme download`

```
xtop theme download <theme>
xtop theme download --all
xtop theme download <theme|--all> --force
```

Downloads one theme or every theme from the official catalog. Files are
verified against the catalog SHA-256, validated as themes, and written
atomically. Existing files are skipped unless `--force` is given.

### `xtop theme path`

```
xtop theme path
```

Prints the user themes directory.

## Layouts

```
xtop layout <command> [arguments]
```

Layouts are JSONC trees of splits and widget leaves. The base build embeds
exactly one built-in layout (`Base`), whose root is the native `base` widget
drawn from sinf data; widget names such as `header`, `cpu` or `network`
resolve through the compiled-in native pack. Every other layout is an
external catalog asset or a user file in the user layouts directory. User
layouts are merged on top of the embedded one and override it by name.

### `xtop layout list`

```
xtop layout list
```

Lists the embedded Base layout, downloaded layouts and user layouts. The
current layout is marked with an asterisk.

### `xtop layout available`

```
xtop layout available
```

Fetches the official catalog and lists every layout with its id, display
name, category, version, author, license and installed state.

### `xtop layout current`

```
xtop layout current
```

Prints the layout persisted in `config.json`, or the current layout mode
when no name is set.

### `xtop layout show`

```
xtop layout show <layout>
```

Prints source, optional path and metadata, followed by the JSONC source when
the layout is stored in the user layouts directory.

### `xtop layout set`

```
xtop layout set <layout>
```

Persists the selected layout. The layout must be installed. Running TUI
instances follow the change on the next tick and reload the layouts
directory if the layout was downloaded after they started.

### `xtop layout download`

```
xtop layout download <layout>
xtop layout download --all
xtop layout download <layout|--all> --force
```

Downloads one layout or every layout from the official catalog. Files are
verified against the catalog SHA-256, validated with the runtime parser,
and written atomically. Existing files are skipped unless `--force` is
given.

`xtop layout install` is an alias for `xtop layout download`.

### `xtop layout check`

```
xtop layout check <file.jsonc|file.json>
```

Runs the same parser used at runtime and reports structural validity. It
does not check whether widget ids resolve in the current kernel build. A
valid file exits with status 0; an invalid file exits with status 1.

### `xtop layout path`

```
xtop layout path
```

Prints the user layouts directory.

## Config and assets

```
xtop config <command> [arguments]
```

### `xtop config download`

```
xtop config download <name>
xtop config download --all
xtop config download <name|--all> --force
```

Downloads a theme or layout by catalog id or display name. `--all` installs
every theme and layout in the catalog. If the name matches one theme and
one layout, both are installed.

### `xtop config generate`

```
xtop config generate
```

Creates `config.json`, `themes/x.jsonc` and `layouts/base.jsonc` when
missing. This is the same operation as `xtop --gen-config`.

### `xtop config path`

```
xtop config path
```

Prints the config directory, themes directory, layouts directory and
installed-assets manifest path.

### `xtop config get`

```
xtop config get <key.path>
```

Prints the selected effective configuration value. Strings are printed raw;
objects and arrays are printed as pretty JSON. Paths use dots and array
indices, for example `alerts.cpu_high` or `keybindings.quit.0`.

### `xtop config set`

```
xtop config set <key.path> <value>
```

Parses the value as JSON when possible, otherwise as a string, then validates
the whole configuration before saving. Theme and layout names are checked
against the installed set. Examples:

```sh
xtop config set theme x
xtop config set update_interval_ms 500
xtop config set alerts.cpu_high 80
xtop config set keybindings.quit '["q","ctrl+q"]'
```

### `xtop config list`

```
xtop config list
```

Prints the effective configuration as pretty JSON.

### `xtop config reset`

```
xtop config reset --yes
```

Restores the default configuration. `--yes` is required to avoid an
accidental reset.

### Catalog and installed metadata

The official catalog is `catalog.json` in the
`github.com/xtop-cli/themes` repository. Theme entries point to the JSONC
sources under `themes/` in that repository; layout entries point to
`xtop-cli/layouts` (and the kernel's embedded base layout where applicable).
Each entry carries:

- `id` and display `name`;
- `version`, `author` and `license`;
- `file` (safe destination file name), `url` (raw asset URL) and `sha256`.

The default catalog URL is
`https://raw.githubusercontent.com/xtop-cli/themes/main/catalog.json`. Set
`XTOP_CATALOG_URL` to use a local file, mirror or test catalog.

Downloads are recorded in `$XDG_CONFIG_HOME/xtop/assets.json` (or the
platform equivalent) with version, author, license and checksum metadata.
The catalog is the source of truth; the manifest describes what is
installed locally.

## Updates

```
xtop update [options]
```

Detects how the running binary was installed and uses the same medium:

- **xpm**: package owner from `xpm query --owner`, updated with
  `xpm install --needed <pkg>`.
- **pacman**: package owner from `pacman -Qoq`, updated with
  `pacman -S --needed <pkg>`.
- **cargo**: detected from the cargo bin directory or `cargo install --list`,
  updated with `cargo install --git https://github.com/xtop-cli/xtop --locked --force`.
- **binary**: standalone release binary, updated with the official prebuilt
  installer for the current platform and binary directory.

Options:

| Option | Description |
| --- | --- |
| `--check` | Print installed/latest versions and whether an update exists. |
| `--dry-run` | Detect the medium and print the command without running it. |
| `--method <auto\|xpm\|pacman\|cargo\|binary\|bin>` | Override detection. `bin` is an alias for `binary`. |
| `--yes`, `-y` | Non-interactive package-manager confirmation and `sudo -n`. |
| `--force` | Reinstall or force a cargo update. |
| `--all-features` | Cargo only: rebuild with every feature. |
| `--version <version>` | Cargo/binary only: target a specific release. |
| `--json` | Print a machine-readable result. |

Package-manager updates use `sudo` when the process is not running as root.
The command never writes configuration outside the platform config directory
(`~/.config/xtop` on Linux, or the macOS/Windows equivalent).

## Kernel dependencies and author APIs

The kernel links the protocol-only `xtop-addon-api` and `xtop-layer-api`
(`0.0.1`) crates as the single source of the shared data model, addon/widget
wire formats, layer protocol and generic runtime-provider bridge. It does
not link `wasmi`: the optional `wasm` provider layer owns the engine. The
published `xtop-plugin-api`, `xtop-widget-api`, `xtop-effect-api` and
`xtop-extension-api` `0.1.1` crates remain legacy author SDKs and are not
kernel dependencies. `default = []`; there are no ecosystem implementation
crates, `[patch]` sections or git dependencies.

## Addons

```
xtop addon <command> [arguments]
```

The base build ships the compiled-in native widget pack (`base` plus the
historical `header`, `cpu`, `memory`, `storage`, `network`, `processes`,
`summary`, `disk_io` and `sensors` renderers), one embedded layout (`Base`),
the embedded `x` theme and the external WASM addon-widget helper client. The
native pack renderers never use WASM. Widget addons are sandboxed WASM
modules that override pack renderers by name; plugin, effect and extension
addons are helper processes; extra layouts/themes are addons too. There are
two families:

- **Catalog assets**: themes and JSONC layouts installed with
  `xtop theme download`, `xtop layout download` or `xtop addon install`.
- **Runtime addons**: one directory per addon under the config root:
  `~/.config/xtop/<kind>/<id>/` with a `manifest.json` and an entrypoint
  where the protocol needs one. Kinds are `plugin`, `effect`, `widget`,
  `layout`, `theme` and `extension`. `plugin`/`effect` addons use the
  `process_json_v1` process protocol, `widget` addons use `wasm_v1`
  modules with the kernel-local widget wire contract (guests use
  `xtop-wasm-contract` from the plugins repository), and the
  extension addons execute process actions. Layout and theme cache their
  catalog data in the existing plural `layouts/` and `themes/` directories.

```sh
xtop addon list
xtop addon available
xtop addon install <name>
xtop addon install --all
xtop addon install <name|--all> --force
xtop addon install --source <path|git-url> [--force]
xtop addon install --binary <url> [--sha256 <hex>] --manifest <path|url> [--force]
xtop addon inspect <id>
xtop addon actions [id]
xtop addon run <id> <action> [params]
xtop addon execute <id> <action> [params]
xtop addon remove <id>
xtop addon path [kind]

# Typed groups: one runtime addon kind at a time
xtop plugin install|list|remove ...
xtop effect install|list|remove ...
xtop widget install|list|remove ...
xtop extension install|list|remove ...
```

`xtop addon run` (alias `execute`) loads an installed plugin, `wasm_v1`
widget or extension addon, sends one `execute` request and prints the
result. `xtop addon inspect` prints the manifest, paths and declared
actions; `xtop addon actions` lists them for one addon or for every
installed addon. `xtop addon list` prints themes and layouts, then the
installed plugin, effect, widget and extension addons, including their
declared action names.

Addons may declare discoverable actions with an optional `actions` array in
`manifest.json`; strings and objects are accepted:

```json
{
  "id": "demo",
  "actions": [
    "ping",
    { "name": "summary", "description": "Show summary", "params": "{}" }
  ]
}
```

The `params` value is the default raw string passed to the action. Addons
without metadata still accept any action through `xtop addon run`; widget
addons default to `status`, `render` and `reload`.

From the TUI, press <kbd>/</kbd> or <kbd>ctrl+p</kbd> (or click anywhere)
to open the command bar. Its **Addons** page opens plugin/extension actions,
applies effects and previews widgets; **Effects** applies an installed
effect live; **Widgets** previews a widget fullscreen (<kbd>Esc</kbd> or a
click closes it). Rows are clickable, and the custom-action entry runs any
action name with optional params.

`xtop addon install` and `xtop addon download` are interchangeable for
catalog names. Each catalog entry carries its version, author and license,
and downloads are verified against the catalog SHA-256.

### Source and binary addons

`--source` accepts a local directory or git URL. Git URLs are cloned with
`git clone --depth 1` into a temporary directory. A process addon source
with a `Cargo.toml` runs `cargo build --release`; the manifest entrypoint is
copied from the source tree when present, otherwise from
`target/release/<basename>`. A `kind = widget` source with
`protocol = wasm_v1` and a root `Cargo.toml` instead builds with
`cargo build --release --target wasm32-unknown-unknown` and copies the
produced `target/wasm32-unknown-unknown/release/*.wasm` (preferring the
manifest entrypoint stem). Sources without `Cargo.toml` must already
contain the manifest and entrypoint. Files are staged in a temporary
directory and renamed into place; `process_json_v1` entrypoints are set to
mode `0755` on unix, while WASM modules are kept as data. `--force` replaces
an existing addon.

`--binary` downloads a precompiled entrypoint with `curl` (local paths and
`file://` URLs also work), verifies `--sha256` when given, and requires
`--manifest <path|url>`. It accepts `process_json_v1` and `wasm_v1`
manifests; `.wasm` modules are installed without the unix executable bit.
Both forms install under the manifest `kind`/`id`. The typed
`xtop <kind> install` groups additionally require the manifest kind to
match the command and fail before building, downloading or staging a
mismatched addon.

A runtime plugin manifest declares `schema`, `id`, `name`, `version`,
`kind`, `protocol`, `entrypoint`, an optional `description` and
`capabilities` (`ReadSystemInfo`, `KillProcesses`, `ModifyConfig`,
`RenderWidgets` or a custom string) plus the optional kernel-side `actions`
metadata described above. `process_json_v1` addons exchange one JSON
request/response object per line over stdin/stdout.

Plugin addons are discovered and registered at startup, independently of
Cargo features. Widget addons with `kind = widget` and `protocol = wasm_v1`
are scanned under `<config>/widget/<id>/`, loaded with the external
provider layer (`wasm`) and registered the same way; invalid manifests or modules are logged and
skipped. Without an installed provider those addons are skipped with an
`xtop layer install wasm` hint; the provider is discovered from the
`xtop` binary, or on `PATH`; when it is missing, WASM widgets are skipped and
the rest of the native pack keeps running. The legacy bare `wasm/` directory remains
a fallback. Effect addons
execute when the persisted `effect` config key matches their manifest id:
the TUI sends one `frame` request per rendered frame and applies the
returned patch. Frame requests use a short 200 ms timeout; a timeout or
protocol error skips that frame and is logged once, then later frames retry
lazily. Extension addons execute process actions.
The typed groups `xtop plugin`, `xtop effect`, `xtop widget` and
`xtop extension` install, list and remove one kind at a time without editing
the kernel source or `Cargo.toml`.

### Effect frame protocol

Effect addons use the same line-delimited JSON process transport with the
`frame` method: request `params` is an `EffectFrame` and response `result`
is an `EffectPatch`. An empty patch means no change.

```json
-> {"id":1,"method":"frame","params":{"width":2,"height":1,"elapsed_ms":16,"cells":[{"x":0,"y":0,"symbol":"A","fg":"reset","bg":{"indexed":4},"modifiers":["Bold"]}]}}
<- {"id":1,"result":{"cells":[{"x":0,"y":0,"symbol":"*","fg":{"rgb":[255,0,0]},"bg":null,"modifiers":["Bold"]}]}}
```

`EffectColor` uses the external-tagged snake_case wire form `"reset"`,
`{"indexed":N}` or `{"rgb":[r,g,b]}`. Patch cells address the frame with
`0..width` / `0..height`; out-of-bounds cells are ignored. Modifier names
are `Bold`, `Dim`, `Italic`, `Underlined`, `Reversed` and `CrossedOut`.

The plural group names `xtop themes`, `xtop layouts`, `xtop addons`,
`xtop effects`, `xtop widgets` and `xtop extensions` are aliases for
`xtop theme`, `xtop layout`, `xtop addon`, `xtop effect`, `xtop widget` and
`xtop extension`.

Process-tree example: download the opt-in layout with
`xtop layout download process_tree` (or `xtop addon install process_tree`);
it is not part of the embedded default set.

## Typed addon installers

```
xtop plugin|effect|widget|extension <command> [arguments]
```

Each typed group manages runtime addons of exactly one kind. `install`
accepts the same options as `xtop addon install`, plus a positional path or
URL as a shortcut for `--source`:

```sh
xtop plugin install <path|git-url> [--force]
xtop plugin install --source <path|git-url> [--force]
xtop plugin install --binary <url> --manifest <path|url> [--sha256 <hex>] [--force]
xtop effect install <path|git-url>
xtop widget install <path|git-url>
xtop extension install <path|git-url>
xtop plugin list
xtop plugin remove <id>
```

`install` parses and validates the manifest before building, downloading or
staging anything, and fails when `manifest.kind` does not match the command
(`plugin`, `effect`, `widget` or `extension`). `list` prints only addons of
that kind; `remove <id>` deletes only that kind's directory, leaving other
kinds with the same id untouched. The generic `xtop addon
install/list/remove` interface keeps working across every kind.

### Plugin addons

```
xtop plugin <command> [arguments]
```

Plugins are `process_json_v1` helper processes installed under
`~/.config/xtop/plugin/<id>/`. A plugin manifest declares `schema`, `id`,
`name`, `version`, `kind`, `protocol`, `entrypoint`, an optional
`description` and `capabilities` (`ReadSystemInfo`, `KillProcesses`,
`ModifyConfig`, `RenderWidgets` or a custom string) plus the optional
`actions` metadata described above. The entrypoint is spawned directly (no
shell) and exchanges one JSON request/response object per line over
stdin/stdout.

```sh
xtop plugin install https://github.com/you/xtop-plugin-example
xtop plugin list
xtop addon inspect example
xtop addon run example ping
xtop plugin remove example
```

Requires `git` for source URLs and `cargo` for sources with a `Cargo.toml`.

### Effect addons

Effect addons use the same `process_json_v1` transport and answer `frame`.
Install them with `xtop effect install <path|git-url>` or `--binary`; the
persisted `effect` config key selects the matching addon, and the TUI sends
one `frame` request per rendered frame.

### Widget addons

```
xtop widget <command> [arguments]
```

The kernel's compiled-in native pack provides `base` plus the historical
`header`, `cpu`, `memory`, `storage`, `network`, `processes`, `summary`,
`disk_io` and `sensors` renderers. Widget addons are optional `wasm_v1`
modules installed under `<config>/widget/<id>/` and loaded through the
runtime provider layer (`wasm`); they never edit the kernel source or
`Cargo.toml`. `xtop widget install` accepts a source directory/git URL or a
precompiled `.wasm` plus manifest; `xtop widget list` and
`xtop widget remove <id>` operate only on widget addons. Refer to a widget
addon in layouts by its manifest name. Widget addons and plugin-provided
widgets override native pack renderers by name; names outside the pack that
no addon provides stay unresolved (the render engine
warns once per name).

### Extension addons

Extensions are `process_json_v1` addons under
`~/.config/xtop/extension/<id>/`. `xtop extension install`, `list` and
`remove` manage them; actions run through `xtop addon run <id> <action>
[params]`.

## Environment variables

| Variable | Effect |
| --- | --- |
| `XDG_CONFIG_HOME` | Overrides the base Linux configuration directory. The kernel stores its files under `$XDG_CONFIG_HOME/xtop`. |
| `XTOP_CATALOG_URL` | Overrides the catalog source used by `theme available`, `layout available` and the download commands. Accepts an HTTP(S) URL, a local path or a `file://` URL. |
| `XTOP_MAX_PROCESSES` | Overrides the process snapshot cap. Default: 200. |
| `XTOP_WASM_DIR` | Overrides the legacy bare WASM directory; widget addons use `<config>/widget/<id>/`. |
| `XTOP_LAYERS_CATALOG_URL` | Overrides the `xtop-layers` catalog URL used by `xtop layer install <name>` (supports local paths/`file://` for mirrors and tests). |


macOS and Windows use their platform configuration directories; see
[configuration.md](configuration.md).

## Exit codes

| Status | Meaning |
| --- | --- |
| 0 | Success, help output, or a clean shutdown. |
| 1 | Runtime failure, such as an unknown theme, a failed download, an invalid layout, a failed clone or a failed addon build. |
| 2 | Usage error, such as a missing argument or an unknown subcommand. |

## Examples

```sh
# Start the TUI
xtop

# Print version, global help and scoped help
xtop --version
xtop update --check
xtop update --dry-run
xtop --help
xtop theme --help
xtop theme download --help

# Headless monitoring
xtop status
xtop status --json
xtop status memory
xtop status cpu --json
xtop processes --sort memory --limit 10
xtop watch --count 5 --interval 2000
xtop info
xtop doctor

# Shell completions
xtop completions bash

# Create the base configuration without starting the TUI
xtop --gen-config

# Inspect what is installed and what is available
xtop theme list
xtop theme available
xtop layout list
xtop layout available

# Install and activate a theme or layout
xtop theme download tokio
xtop theme set tokio
xtop layout download "CPU Focus"
xtop layout set "CPU Focus"

# Install everything from the official catalog
xtop config download --all

# Configuration management
xtop config get theme
xtop config set update_interval_ms 500
xtop config list
xtop config reset --yes

# Change the theme of a running instance
xtop --change-theme madrid
```

## Related documentation

- [usage.md](usage.md): TUI keybindings and overlays.
- [configuration.md](configuration.md): configuration schema and paths.
- [customization.md](customization.md): themes, layouts and runtime widgets.
- [plugin.md](plugin.md): plugin architecture and authoring.
- [core.md](core.md): what the reusable kernel core provides.

## Layers

```
xtop layer <command> [arguments]
xtop <layer> [command] [flags]
```

Layers are top-level capabilities separate from addons. The built-in
`system` layer uses the native pack and JSONC layouts; external layers
install under `~/.config/xtop/layers/<name>/`. Every subcommand and every
layer command has English `--help` (`xtop layer --help`,
`xtop layer install --help`, `xtop net --help`, `xtop net interfaces --help`,
...).

| Command | Description |
| --- | --- |
| `xtop layer install <name\|path\|url> [--repo <path\|url>] [--force]` | Source install: catalog, local directory, or git URL; a `Cargo.toml` is built with `cargo build --release` (default; no prebuilt binary needed) |
| `xtop layer install <name> --binary <url> --manifest <path\|url> --sha256 <hex> [--force]` | Prebuilt install: download a precompiled layer binary with SHA-256 verification; does not run `cargo build` |
| `xtop layer list` | List the built-in `system` layer and installed layers, marking the active one with `*` |
| `xtop layer use <name>` | Persist `config.json` `"layer"` for new sessions (`system` returns to native layouts) |
| `xtop layer remove <name>` | Delete an installed layer directory and reset the active layer to `system` when needed |
| `xtop layer info <name> [--json]` | Print manifest metadata (commands, actions, config schema, state) |
| `xtop layer run <name>` | Run the interactive TUI with that layer (`system` runs the native layouts) |
| `xtop layer config <layer> [get <key>\|set <key> <value>\|reset]` | Show or edit `~/.config/xtop/layers/<layer>/config.json` using schema defaults |

Installed layers are invoked directly as `xtop <layer> ...`: with no
arguments they open the continuous TUI view; a command word runs the layer's
command protocol and prints stdout/stderr with its exit code; `--help`
renders layered English help from the manifest. Native layers are persistent
processes speaking line-delimited JSON (`describe`, `render`, `command`,
`shutdown`); `runtime: wasm` layers are routed through the installed
provider layer (`xtop layer install wasm`) or fail with that install hint.
The layer `config.json` is passed in render/command requests; declared state
(`selection`, `search`, `sort`, `focus`, `fullscreen`) is passed back by the
kernel. Scenes are declarative (`Split`, `Panel`, `Text`, `Gauge`, `Bar`,
`Sparkline`, `Chart`, `Table`, `ProcessTable`, `Widget`) with a controlled
versioned `Draw` escape, clipped/capped and styled from the active xtop
theme.
