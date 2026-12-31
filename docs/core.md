# Kernel core

The kernel is one Cargo package with one library (`src/lib.rs`) and one
binary (`src/main.rs`). The library is split into three areas with a strict
dependency direction:

```
core  <-  tui
  ^
  |
 cli
```

`src/core` is the reusable part. It does not render terminal frames and does
not parse command-line arguments; the TUI and the CLI consume it.

## Package layout

```
src/
  lib.rs                 library surface: bootstrap, core, cli and tui
  main.rs                binary entry: xtop::cli::run()
  bootstrap.rs           composition root: providers, themes, layouts, plugins
  core/
    addons/              runtime addons: manifest/discover, process host,
                         external WASM host client and draw-list replay
    assets/              default asset seeding and config persistence
    config/              persisted schema, keybindings and platform paths
    layout/              layout model, JSONC loader and layout modes
    plugins/             plugin manager driven through HostState
    providers/           system sampling and platform probes
    state/               live state, histories, host impls and process query
    theme/               theme model, loader, persistence and contrast
  cli/                   argument dispatch and management commands
  tui/                   run loop, input, rendering and terminal backends
```

The TUI ships a compiled-in native widget pack under `src/tui/packs/`,
drawn directly from the sinf-backed `WidgetState` snapshot. The pack is the
default and provides `base` plus the historical `header`, `cpu`, `memory`,
`storage`, `network`, `processes`, `summary`, `disk_io` and `sensors`
renderers, so historical layouts work without WASM. It is plain Rust in the
kernel: no runtime addon API dependency or WASM. Runtime widget addons and
plugins remain optional overrides by name and keep precedence over the pack.

`src/bootstrap.rs` is the only module that names concrete providers,
plugins, extensions and effects. `core` is frontend-agnostic and
adapter-free. The audit enforces that `core` never references `cli`, `tui`
or a concrete adapter (and `core::plugins` never references `core::state`);
`tui` never references `cli`; the CLI reaches the TUI only through
`src/cli/commands/tui.rs`.

## System data providers

`core/providers` produces a `SystemSnapshot` through the kernel-local
`SystemDataProvider` host interface in `core/plugins/runtime` and the shared
model in `xtop-addon-api::model`.

- `SinfProvider::try_new()` returns a `sinf::Error` when the kernel sources
  cannot be initialized; bootstrap and the CLI propagate it. `new()` is a
  test-only convenience that expects success. GPU enumeration defaults to
  sinf's fast name-only path (`Gpus::new_with_refreshed_names`) to avoid
  loading Vulkan/NVML at startup; set `XTOP_GPU_DETAILS=1` for full GPU
  usage/memory/temperature collection (opt-in, higher RSS and startup cost).
  Component temperatures refresh on a 5 s cadence while CPU details refresh
  each tick; slow disk details, batteries and fallbacks keep their own caches.
- `SinfProvider` is the primary provider (`sinf 0.1.4`, the full provider with
  the extended details). It samples CPU, memory, swap, disks and disk I/O,
  network interfaces, processes, load average and uptime with `sinf`,
  including its extended data:
  - `System::cpu_details()`: governor, min/max frequency, per-core
    temperature and package power.
  - `System::memory_details()`: buffers, page cache, shared memory,
    reclaimable slab, PSI pressure, NUMA, zram and EDAC modules.
  - `Disk::kind()/inodes()/mount_options()/health()/partitions()`: disk
    kind, inode usage, mount options, SMART health and partitions.
  - `NetworkData::wireless()/ip_networks()` and `Networks::routes()/
    dns_servers()/connections()`: wireless SSID/signal, interface IPs,
    routes, DNS and open sockets.
  - `Process` extended fields: I/O, priority/nice, affinity, security
    context, cgroup limits, TCP usage, thread kind, open-file list and
    namespaces for the kept (top-CPU) processes.
  - `sinf::gpu::Gpus` for GPU identity/usage/memory and
    `sinf::user::Users` for uid→name resolution.
  - `core/providers/sinf/provider/details/` maps these types to the shared
    `SystemDetails` contract; the rest of `core/providers/sinf/provider/`
    holds the provider, refresh, rate and snapshot assembly.
    `provider/system_info.rs` captures the initial system identity and
    `provider/snapshot/{gpu,disk_io}.rs` map those snapshots. Every provider
    file stays at or under 100 lines.
  - `SystemDetails.memory` stays `None` unless sinf reports extended memory
    (buffers/cache/shared/slab, pressure, zram or NUMA); process details
    only contain rows that were actually collected within the detail budget.
    Per-CPU details match by `cpu_index`.
- Platform probes under `core/providers/sinf/platform/` are a deliberately
  small fallback set: batteries on Linux, macOS and Windows, the shared
  nvidia-smi GPU fallback plus Linux sysfs, macOS mount options, the
  shared desktop/shell environment probe (`platform/shared/env.rs`), the
  Windows SID→RID process-user mapping and the unix process-user id string.
  The tree is crate-private. Batteries refresh every 15 s; the macOS
  mount-options and native GPU fallbacks every 30 s, and the mount fallback
  only runs when sinf supplied no options while the GPU fallback only runs
  when sinf lists no GPUs. sinf supplies CPU usage/details, GPUs, interface
  IPs, thread counts, mount options on Linux and Windows and user names.
  Each platform module owns its capability/cadence files
  (`platform/{linux,macos,windows,fallback}/{capabilities,cadence}.rs`).
  On Windows the provider reads thread counts from
  `Process::thread_count()`, leaves process state empty and a zero start
  time at age 0, and marks unavailable load/GPU values as NaN. Open-file
  lists on Windows are opt-in with `XTOP_OPEN_FILES=1` (`System::open_files_lists`
  resolves the batch in ~60-80 ms for the top processes), while Linux and
  macOS keep collecting them by default. Windows also
  uses relaxed cadences for expensive sinf calls: CPU details every 5 s (WMI
  thermal zone, power-scheme/frequency queries), components every 30 s and a
  15 s TTL for snapshot routes/DNS (`details::NetworkMetaCache`), while the
  unix-only top-task refresh is skipped. Linux, macOS and fallback keep the
  historical behavior and cadences in their own modules. GPU enumeration
  defaults to sinf's names-only path on every platform (DXGI on Windows);
  full usage/memory stays opt-in via `XTOP_GPU_DETAILS=1`.
- `CompositeProvider` merges the primary provider with plugin data
  providers. `snapshot()` starts from the primary and overlays empty
  `disk_io`, `batteries`, `gpus` and `sys_info` from extras; otherwise the
  primary wins and extras only fill the gaps.
- The process snapshot is sorted by CPU usage and capped by
  `XTOP_MAX_PROCESSES` (default 200). Expensive per-process network
  accounting and open-file resolution are bounded to the top processes and
  use sinf's batch APIs (`System::process_network_usages`,
  `System::open_files_lists`); on Windows the opt-in open-file list comes from
  one handle-table snapshot per batch and thread counts come from the process
  entry instead of a per-PID thread scan. Component temperatures refresh
  through `Components::refresh_temperatures()`, and the routes/DNS collectors
  use sinf's cached variants underneath the snapshot TTL cache.

Missing hardware is reported as an empty value or `None`. The core does not
fabricate readings. Values sinf marks as unavailable on Windows (load
average, GPU utilization/temperature, process state, unknown start times)
render as `n/a`/`null` or stay empty instead of fake zeros. Process fields
the OS refuses to expose (user, command line, executable path) stay `None`:
the TUI renders them as `?` and the headless process table as `-`.

## Snapshot model

The model is defined once in `xtop-addon-api::model` with serde/default
support and is shared by the kernel and `xtop-layer-api`. It includes:

- `CpuInfo`, `MemoryInfo`, `SwapInfo`, `DiskInfo`, `DiskIOInfo`,
  `NetworkInfo`, `LoadAvg`, `BatteryInfo`, `GpuInfo` and `SystemInfo`.
- `ProcessInfo` with the extended process fields (command line, executable
  path, parent PID, start time, run time, users, groups, working directory,
  threads, file descriptors, disk totals and session id).
- `SystemSnapshot`, the per-tick aggregate consumed by the TUI and plugins.
  Its optional `details` (`SystemDetails`) carries the sinf extended data:
  `MemoryDetails`, `DiskDetails` (kind, inodes, SMART, partitions),
  `NetworkDetails` (MAC, wireless), `ProcessDetails` (I/O, priority,
  security, cgroups, TCP usage, namespaces) plus routes and DNS servers.

## Live state and history

`core/state` owns `AppState`; its inherent API is split across
`state/app/{mod,plugins,settings,tick,processes,ui}.rs`.

- The cached snapshot from the last tick.
- Bounded histories for per-core CPU, memory, network RX/TX, disk
  read/write and load.
- Per-process CPU history used by process widgets.
- Process search, sorting and selection state.
- Theme and layout selection.
- Alert thresholds, update interval and keybindings.
- Widget style resolution and the uid-to-name map.

History buffers are bounded by the configured `history_points`, so memory
stays flat during long sessions.

`state/process_query.rs` holds the shared process filter/sort/limit used by
the TUI and the CLI, so both apply the same Unicode case behavior.
`state/host.rs` implements the plugin host contract for `AppState`.

The state module also exposes shared view-control types (input mode,
fullscreen target, command bar state). TUI action dispatch and palette
behavior live in `src/tui`, not in `core`.

## Configuration

`core/config` owns the persisted schema and platform paths.

- `config.json` stores the theme, layout mode and name, update interval,
  history points, alert thresholds, keybindings, widget style and effect.
- Values are validated when loaded. The update interval is clamped to
  `100..=3_600_000` milliseconds to prevent a busy sampling loop.
- Missing or invalid files fall back to defaults; a partial write does not
  reset a running instance.
- The config directory is platform-aware: XDG on Linux, Application Support
  on macOS and AppData on Windows.

See [configuration.md](configuration.md) for the full schema.

## Themes

`core/theme` loads JSONC theme files and normalizes them for WCAG contrast.

- Only the base `x` theme is embedded; a fresh base ships no other built-in
  themes. The other eleven themes are external catalog assets installed with
  `xtop theme download`, and themes users add to the config directory are
  always kept.
- Theme files carry an explicit background and foreground plus a 16-slot
  palette with fixed roles.
- Contrast normalization happens in memory; user files are never rewritten.
- `core/config/persist.rs` exposes the persisted theme and layout to the CLI
  and the TUI run loop, which is how `xtop --change-theme` and
  `xtop layout set` reach running instances.

## Layouts

Layout definitions come from the internal `core/layout` module and the user
config directory. Only one layout is embedded: `bootstrap::base_layout_defs` builds
`Base`, whose root is the single native `base` widget node. Every other
layout (including Dashboard and the Detail presets) is a JSONC file in the
user layouts directory, installed from the catalog with `xtop layout
download` or added by the user. `bootstrap::load_layout_defs` merges the
embedded `Base` with those files, with user layouts replacing built-ins by
exact name and the embedded layout always first/fallback.

The layout model and parser live in `core/layout`; rendering the tree is a
TUI concern. `xtop layout check` uses the same parser without
starting the TUI. The native pack (`src/tui/packs/`) resolves `base` and the
historical widget names through the internal pack catalog
(`tui/layout/pack_table.rs`); names outside the pack stay unresolved until a
widget addon or plugin provides them.

## External asset catalog

`catalog.json` in the `xtop-cli/themes` repository lists every downloadable
theme and layout. Theme entries point to JSONC files under `themes/` in that
repository; layout entries point to `xtop-cli/layouts` (and the kernel's
embedded base layout where applicable). Entries carry `id`, display `name`,
`category` (layouts), `version`, `author`, `license`, `file`, raw `url` and
`sha256`. The kernel keeps only the base `x` theme seed
(`assets/themes/x.jsonc`) and the native `Base` layout embedded; catalog
themes and layouts are addons fetched into the user config directory.

`XTOP_CATALOG_URL` overrides the catalog source for mirrors, tests or local
files. Downloaded metadata is recorded in `assets.json` next to
`config.json`.

## Plugins and extensions

`core/plugins` owns the plugin lifecycle.

- `PluginManager` registers plugins, creates per-plugin data directories,
  ticks them, dispatches keys, collects data providers and widgets,
  executes named actions and disables them on shutdown. Its methods take
  `&mut dyn HostState`, so `core::plugins` does not depend on `AppState`.
- `core/state/host.rs` implements the contract `HostState` for
  `AppState`, so plugins never depend on kernel types.
- Capability checks gate system reads, widget rendering and process
  termination.

The base build compiles no plugins in. Runtime `process_json_v1` plugin
addons are registered at startup, and plugin-provided widgets keep
precedence over the compiled-in native pack renderers.
Widget addons are installed under `<config>/widget/<id>/` with a `wasm_v1`
manifest and are routed through the installed runtime provider layer
(`provides: ["wasm"]`; `core/addons/wasm/client` is now a provider-backed
session); their wire contract is `xtop-addon-api::widget`. `wasm_v1`
plugins/effects/extensions and `runtime: wasm` layers use the same generic
provider bridge. Without a provider they do not run and the message points
to `xtop layer install wasm`. The native pack renderers never go through
WASM.

## Runtime addons

`core/addons` is the first runtime addon system. The base build ships one
layout (`Base`), one theme (`x`) and the compiled-in native widget pack
(`base` plus the historical widget renderers); runtime
addons (including widget addons that provide extra widget names) are
installed on demand into the config root:

```
~/.config/xtop/{plugin,effect,widget,layout,theme,extension}/<id>/
```

Layout and theme keep their existing plural asset directories
(`layouts/`, `themes/`). Every other kind uses the singular directory from
`xtop_addon_api::AddonKind::dir_name()`.

The CLI exposes the generic `xtop addon` interface plus one typed group per
executable kind (`xtop plugin`, `xtop effect`, `xtop widget`, `xtop
extension`). `install` accepts `--source`/`--binary` or a positional
path/URL and rejects a manifest whose kind differs from the command before
staging; `list` and `remove <id>` operate only on that kind.

- `manifest.rs` reads `<addon>/manifest.json`, validates it with the
  `xtop-addon-api` manifest contract, and resolves the entrypoint relative to the addon
  directory. Missing, non-file or escaping entrypoints are rejected;
  `process_json_v1` entrypoints must also be executable on unix, while
  `wasm_v1` modules are validated as data files.
- `discover.rs` lists installed addons per kind, sorts by id and skips
  invalid directories with a warning on stderr.
- `host.rs` implements `process_json_v1`: it spawns the entrypoint directly
  (no shell and no arguments), keeps child stdin/stdout, reads one JSON
  response per line on a reader thread, matches request ids with a
  per-request timeout (5 s by default), kills and restarts the child after
  failures, and shuts it down on `Drop`.
- `plugin.rs` exposes `AddonPlugin`, which implements the kernel-local
  `core::plugins::runtime::Plugin`. It maps manifest capabilities, sends `tick`
  with `{unix_time, tick}`, forwards `execute` with `{action, params}` and
  sends `shutdown` on disable. The process starts lazily on the first
  request and restarts after a failure.
- `install.rs`/`source.rs` install local paths, git URLs and precompiled
  binaries. Git URLs are cloned with `--depth 1`; a `Cargo.toml` triggers
  `cargo build --release` for process addons. A `kind = widget` +
  `protocol = wasm_v1` source with a root `Cargo.toml` is built with
  `cargo build --release --target wasm32-unknown-unknown` and the produced
  `target/wasm32-unknown-unknown/release/*.wasm` module (preferring the
  manifest entrypoint stem) becomes the installed entrypoint. Installs are
  staged in a temporary directory, renamed into place and, on unix, chmod
  `0755` only for `process_json_v1` entrypoints; WASM modules are stored as
  data. `--binary` verifies the optional SHA-256 and accepts
  `process_json_v1` or `wasm_v1` manifests. Typed installs pass an expected
  `AddonKind`; `source.rs` checks it right after parsing the manifest and
  `install.rs` checks it again in `stage`, so a mismatch never builds,
  downloads or registers anything.
- `effect.rs` loads the installed effect addon whose manifest id matches
  the persisted `effect` config key, sends `frame` requests on every
  rendered frame and applies the returned `EffectPatch`. It uses a 200 ms
  timeout, skips and logs a failing frame once, and retries lazily on later
  frames. `frame.rs` converts a ratatui `Buffer` to `EffectFrame` and back,
  mapping symbols, reset/indexed/RGB colors and the Bold, Dim, Italic,
  Underlined, Reversed and CrossedOut modifiers.
- `src/bootstrap.rs` discovers plugin-kind addons at startup and registers
  each `AddonPlugin`; failures are logged and do not abort startup. It then scans widget-kind addons for `wasm_v1`
  manifests, loads each entrypoint through the provider-backed
  `core::addons::wasm::load_wasm` session and registers the
  result through the same plugin manager. Plugin-addon and widget-addon
  loading stay independent. Effect addons are selected by the TUI through the
  persisted `effect` key. Extension addons execute process actions.

The TUI effect host always uses runtime effect addons: the persisted
`effect` key selects the matching installed addon, and effects apply
`EffectPatch` directly to the buffer. There is no compile-time effect.

## Assets and composition root

`core/assets` owns the external asset lifecycle:

- `base.rs` embeds the `x` theme and the native `Base` layout and creates
  them on first run or with `--gen-config`.
- `catalog.rs` parses and validates `catalog.json`, including safe file
  names, versions, authors, licenses and SHA-256 fields.
- `download.rs` fetches the catalog and assets (curl or local file),
  verifies checksums, validates JSONC, writes atomically and records the
  installed version in `assets.json`.
- `installed.rs` stores the local manifest used by `theme list` and
  `layout list`.

`src/bootstrap.rs` is the single assembly point used by the TUI and the
CLI. It builds the concrete provider, loads themes and layouts, constructs
`AppState`, registers runtime addons and collects plugin providers.

`core/state/persist.rs` persists the runtime-owned config fields on exit.

A headless consumer can reuse the same path:

```rust
let state = xtop::bootstrap::initialize_state(&config_dir)?;
```

The CLI's `status`, `processes`, `watch` and `doctor` commands consume the
core directly without creating a terminal or starting a TUI. They use the
same providers, config paths and asset metadata as the interactive app.

## Data flow

1. The CLI parses arguments or starts the TUI.
2. Asset seeding runs first; `src/bootstrap.rs` then builds `AppState`.
3. On every tick the provider refreshes and returns one `SystemSnapshot`.
4. `AppState` caches the snapshot and appends history points.
5. Plugins tick and may contribute providers or widgets.
6. The TUI renders the active layout; the CLI can read the same state
   without rendering.

The render path never resamples the system. Every widget and plugin in a
frame sees the same snapshot.

## Platform coverage

| Signal | Linux | macOS | Windows | Fallback |
| --- | --- | --- | --- | --- |
| CPU usage and frequency | yes | yes | yes | empty |
| Per-core temperature | coretemp when the mapping is unambiguous | aggregate only | aggregate via thermal zones | none |
| Memory and swap | yes | yes | yes | empty |
| Load average | yes | yes | n/a (sinf `Unsupported`) | empty |
| Disks and mount options | yes | yes | yes | partial |
| Network interfaces and IPs | yes | yes | yes | partial |
| Process fields | yes | yes | yes, without state or open-file lists | partial |
| Batteries | sysfs | pmset | GetSystemPowerStatus | empty |
| GPU | nvidia-smi plus Linux sysfs | nvidia-smi | nvidia-smi; sinf DXGI usage/memory, no temperature | empty |
| Package power | Intel RAPL | none | none | none |

## Feature flags

The base build (`default = []`) ships the compiled-in native widget pack
(`base` plus the historical widget renderers), one embedded layout (`Base`),
the embedded `x` theme, the internal layout loader, the built-in `system`
layer and the generic runtime-provider bridge. The native pack is plain Rust
in the kernel: it needs no pack crate, feature or WASM. The optional
provider layer (`wasm`) owns the WASM engine and lets WASM guests override
pack renderers or implement layers without rebuilding the kernel.

Plugins, effects, widgets, extra layouts/themes, extensions and layers are
runtime addons/installables. The kernel links the protocol-only
`xtop-addon-api` and `xtop-layer-api` (`0.0.1`) crates as the single source
of the model and wire contracts; internal interfaces live in
`core/plugins/runtime` (plugin host) and `core/pack` (native pack render).
There are no internal copies of the public protocol types. `cargo build` and
`cargo build --no-default-features` produce the same base build.

The kernel has no `wasmi` dependency, no ecosystem implementation crate and
no `[patch]` section or git dependencies. Layout loading lives in
`core/layout`, addons in `core/addons`, layers in `core/layers` and the
provider-backed WASM widget adapter plus draw-list replay in
`core/addons/wasm`. The four published `0.1.1` author crates remain legacy
SDKs; the two new protocol crates are `0.0.1`.

## Data honesty and safety

- Hardware data is never invented. Missing sensors, batteries or GPUs
  produce empty states.
- Plugin capability checks return `Result`; denied reads produce a
  recoverable error.
- Process plugin/effect addons are not sandboxed beyond the process
  boundary; WASM guests are sandboxed inside the `wasm` provider layer by
  fuel, memory and import limits.
- The kernel `ProcessInfo` includes an `environ` field for native
  consumers; the WASM guest contract does not expose it. Do not log or
  publish environment contents.

## Building and testing

```
cargo build --locked
cargo test --locked
./scripts/ci.sh
```

The committed `Cargo.lock` is authoritative: clippy, check, test and the
no-default check run with `--locked`, locally and on the ubuntu/macos/windows
CI matrix. The release workflow also smoke-tests `xtop status --json`.

`scripts/ci.sh` runs formatting, clippy, check, tests, a no-default build and
the structural audit. The audit runs the 100-line source gate
(`scripts/structure.sh`: every hand-written source, test and script/installer
file is at most 100 lines; the allowlist is empty and may only shrink) and
covers >250-line watch listings, markers, re-exports, per-area line budgets,
the `core`/`cli`/`tui` dependency direction, `plugins → state = 0`, concrete
adapters in `core = 0` and OS api/cfg outside `platform/` trees = 0.

Addon coverage uses committed fixtures for source `process_json_v1`
plugin, effect and extension addons, binary installs, and a `wasm_v1`
widget module that is installed, loaded and executed. The typed
`plugin`/`effect`/`widget`/`extension` groups are covered for kind-scoped
install, list and remove, including the pre-install kind mismatch check.

The kernel links the protocol-only `xtop-addon-api` and `xtop-layer-api`
crates (`0.0.1`) and no `wasmi`. The published `0.1.1` author crates are
legacy SDKs for external consumers, not kernel dependencies.

## Related documentation

- [commands.md](commands.md): every CLI command and option.
- [configuration.md](configuration.md): config schema and paths.
- [customization.md](customization.md): themes, layouts and runtime widgets.
- [plugin.md](plugin.md): plugin contract and authoring.
- [multi-repo.md](multi-repo.md): the wider ecosystem and repository split.

## Layers

`core/layers` owns layer manifests (`xtop-layer.json` validation and
entrypoint resolution), discovery under `<config>/layers/<name>/`,
per-layer `config.json` with schema defaults, the native JSON-line process
host with short render/timeouts and output/scene caps, the generic runtime
provider bridge, the `xtop-layers` catalog/index fetcher and the installer
(local path, git clone + cargo build, catalog routing, prebuilt
`--binary/--manifest/--sha256`, `--force`). The built-in `system` layer maps
to the native pack and JSONC layouts. `tui/layers` renders the declarative
scene (`Split`, `Panel`, `Text`, `Gauge`, `Bar`, `Sparkline`, `Chart`,
`Table`, `ProcessTable`, `Widget`, `Draw`) following the active theme, keeps
the last good frame on render failure/timeout and routes `?` help and layer
actions.

Layer test coverage uses local fake layers and a fake provider for the CLI
integration tests; the real layer repos live under `xtop-layers/` (`net`,
`dev`, `wasm` provider and `catalog`) and keep their own unit tests.
