# Changelog

## [0.1.3] - 2026-12-31

- Published to crates.io as `xtop-cli 0.1.3` and to GitHub Releases (tag
  `v0.1.3`, six prebuilt targets with `SHA256SUMS` and cosign signature) on
  2026-12-31.
- Consumes the published crates.io `sinf` `0.1.4` release (local path dependency removed); refresh/layer performance and cross-platform provider fixes come from that release.
- Performance/resource optimizations: default GPU enumeration now uses
  sinf's fast PCI/name-only path (`Gpus::new_with_refreshed_names`) with
  opt-in full details via `XTOP_GPU_DETAILS=1`; initial `System` refresh no
  longer loads tasks for every process (top processes only); component
  temperature refresh is cached on a 5 s cadence; `processes` snapshot maps
  only the kept top-N rows; one-shot sampling uses a single refresh after an
  adaptive warm-up instead of a fixed 200 ms delay plus two refreshes;
  `hardware` and `connections` call sinf directly instead of building the
  full provider. Measured: `status --json` ~720 -> ~320 ms and ~92 -> ~8 MB
  RSS; `hardware` ~370 -> ~44 ms; `connections` ~320 -> ~26 ms; steady tick
  ~135 -> ~82 ms CPU.
- Populated network packet/error/drop/multicast/
  collision/MTU/link-speed fields plus link operational state/carrier/duplex
  in the shared model; mapped TCP-style network accounting and routes/DNS
  details for the net layer.
- Enforced the 100-line source rule for every hand-written source, test and
  script/installer file via `scripts/structure.sh` and an empty, shrink-only
  allowlist; split all historical debt recursively (including installer
  scripts, which now bootstrap helper modules) and updated audit/docs.
- Added protocol-only `xtop-addon-api` and `xtop-layer-api` (`0.0.1`) in the
  `api` workspace; the kernel links both as the single source of the shared
  model, addon/widget wire formats, layer protocol and provider bridge.
  Removed kernel copies (`core/plugin_contract`, `core/render`,
  `core/addons/contract`); internal interfaces live in `core/plugins/runtime`
  and `core/pack`. The four `0.1.1` author crates remain legacy SDKs.
- Added the layer subsystem: manifests, discovery, per-layer config schema,
  persistent native JSON-line host with timeouts/caps and last-good-frame
  behavior, install from catalog/local path/git/prebuilt (`--repo`,
  `--binary`, `--manifest`, `--sha256`, `--force`), `xtop layer
  install|list|use|remove|info|run|config`, direct `xtop <layer> ...`
  commands, English `--help` at every level, built-in `system` layer, TUI
  layer view with declarative scene renderer (`Split`, `Panel`, `Text`,
  `Gauge`, `Bar`, `Sparkline`, `Chart`, `Table`, `ProcessTable`, `Widget`)
  and controlled versioned `Draw` escape, actions/state/theme support.
- Added generic runtime-provider bridge in the kernel and the `wasm` provider
  layer (`xtop-layers/wasm`, wasmi) absorbing `xtop-wasm-host`; routed
  `wasm_v1` widgets/plugins/effects/extensions and `runtime: wasm` layers
  through the provider with a clear `xtop layer install wasm` hint when
  missing; kernel stays free of WASM engines.
- Added `xtop-layers/` workspace with `catalog`, `net`, `dev` and `wasm`
  repos: `net` (interfaces, rates, packet rates, errors, routes, DNS, network
  processes, responsive compact layout, Draw sparklines, quick commands
  `summary|interfaces|processes|routes|dns`, actions and config),
  `dev` (developer tool filter, CPU/memory history chart, details, actions,
  quick commands `summary|processes|tools`) and the `wasm` provider.
- Release version set to `0.1.3`.
- Windows/platform discriminants in the sinf provider: process thread counts
  use `Process::thread_count()` instead of enumerating every system thread per
  PID, process `state` stays empty and a zero start time yields `run_time` 0,
  and unavailable load average and GPU usage/temperature values are NaN and
  render as `n/a`/`null` instead of fake zeros. Resolving open files on
  Windows costs ~60-80 ms per batch of top processes, so Windows open-file
  lists are opt-in through `XTOP_OPEN_FILES=1`; when enabled they use
  `System::open_files_lists` (one sinf handle-table snapshot per batch). Full
  GPU details are opt-in through `XTOP_GPU_DETAILS=1` on every platform now
  that sinf exposes a names-only Windows path. Linux/macOS behavior is
  unchanged; the discriminants live per platform in
  `core/providers/sinf/platform/{linux,macos,windows,fallback}/`.
- Windows TUI/provider cadence discriminants: the unix-only top-task refresh
  is skipped, snapshot routes/DNS use a 15 s TTL cache (`NetworkMetaCache`)
  fed by sinf's `routes_cached`/`dns_servers_cached`, and CPU
  details/components refresh every 5 s/30 s instead of 2 s/5 s because those
  sinf calls cost milliseconds each on Windows (WMI thermal zone,
  power-scheme/frequency queries, DNS lookup). Linux/macOS cadences and
  behavior are unchanged; ticks on the test host go from ~32 ms to ~22 ms and
  steady TUI CPU mean from 2.79 % to 2.01 %.
- sinf update integration (`sinf 0.1.4`): xtop drops its own Windows CPU sampler and background
  GPU loader (`platform/windows/{cpu,gpus}/`), the no-op
  `platform/shared/cpu_usage.rs`, and the deferred-GPU
  `ensure_gpus_ready`/`wait_for_gpus` hooks. Per-core CPU usage comes from
  sinf on every platform, GPUs default to sinf's names-only enumeration (DXGI
  on Windows; full details with `XTOP_GPU_DETAILS=1`), TCP usage for detailed
  processes is batched with `System::process_network_usages`, component
  temperatures refresh with `Components::refresh_temperatures()`, and the CPU
  refresh kind honors xtop's 100 ms minimum tick interval through
  `CpuRefreshKind::with_min_interval`. On the test host `status --json` drops
  from ~0.76 s to ~0.34 s, `status gpu` takes ~60 ms by default (PDH is only
  created on the opt-in full path, ~0.65-0.72 s), and steady watch ticks stay
  ~20-35 ms; `processes --json` is ~0.36-0.40 s by default and ~0.43 s with
  `XTOP_OPEN_FILES=1` (top-10 batch).
- Windows CLI test isolation also sets `APPDATA`, and cfg-gated test imports
  plus test-only helper attributes keep `cargo clippy -D warnings` clean on
  Windows.

- Added a native Rust widget pack under `src/tui/packs/` that compiles in the
  historical `header`, `cpu`, `memory`, `storage`, `network`, `processes`,
  `summary`, `disk_io` and `sensors` renderers alongside `base`. The pack is
  the default and needs no WASM, addon API or `xtop-*` dependency, so the
  historical layouts render without runtime widgets. WASM and plugin widgets
  remain available as optional overrides by name and keep precedence.
- This work is included in the published `0.1.3` release.

## [0.1.2] - 2026-12-11

- Release 0.1.2 is self-contained: `xtop-cli` has no `xtop-*` dependencies
  and uses `sinf 0.1.1` instead of `sysinfo`. The base interface is native;
  plugins, effects, widgets and extensions install at runtime with
  `xtop plugin|effect|widget|extension install`. The runtime JSON contract is
  internal and no addon API crate is published; the four author APIs remain
  independent. WASM widgets use the external `xtop-wasm-host` helper.
- Published to crates.io as `xtop-cli 0.1.2` on 2026-12-11.
- The bullets below record the development path; intermediate references to
  `xtop-addon-api`, an internal WASM sandbox or linked API crates were
  superseded by the final self-contained release described above.
- Addon actions are now discoverable and usable without MCP. Manifests may
  declare an optional `actions` array; `xtop addon inspect`, `xtop addon
  actions` and `xtop addon run` (alias `execute`) expose and run them, and
  `addon list` shows declared action names. The command bar gained
  Addons/Effects/Widgets pages with clickable rows, live effect switching,
  fullscreen widget previews and a custom-action input.
- Added the first runtime addon system: `xtop-addon-api` is a dependency and
  `core/addons` discovers addons under `<config>/<kind>/<id>/`, validates
  manifests and entrypoints, and lists plugin, effect, widget, layout, theme
  and extension addons. Plugin-kind `process_json_v1` addons are registered
  at bootstrap as `AddonPlugin`s, independently of Cargo features; widget-kind
  `wasm_v1` addons are loaded through the WASM host after them, also
  independently.
- Added the line-delimited JSON process host: direct spawn without a shell,
  reader thread, 5 s request timeout, kill/restart on failure and shutdown
  on drop. `AddonPlugin` sends `tick`/`execute`/`shutdown`, maps manifest
  capabilities, starts lazily and restarts after failures.
- Extended `xtop addon`: `execute <id> <action>` runs an installed process
  plugin or extension, `list` shows runtime addons, `path [kind]` prints every addon
  root, `remove <id>` deletes executable addons, and `install`
  gained `--source` (local/git, cargo build, atomic rename), `--binary`
  (curl, optional SHA-256) and `--force` while keeping catalog theme/layout
  installs unchanged. Process entrypoints keep mode 0755 on unix; WASM
  widget sources build with
  `cargo build --release --target wasm32-unknown-unknown`, copy the
  produced module (preferring the manifest entrypoint stem) and install it
  as data without the executable bit.
- Effect addons now execute. `xtop-addon-api` adds `EffectFrame`,
  `EffectCell`, `EffectColor` and `EffectPatch` plus the `frame` process
  method (request frame, response patch). The TUI converts the rendered
  ratatui buffer, applies returned patches, uses a 200 ms timeout, logs a
  failing frame once and retries lazily. The TUI always selects an installed
  effect addon by the persisted `effect` id; there is no compile-time effect.
- Widget addons now run. The internal WASM host exposes
  `load_wasm(path) -> Result<Box<dyn Plugin>, String>` over the same
  `Guest::load` + `WasmWidgetPlugin` path used by `discover`. Bootstrap scans
  `<config>/widget/<id>/` for `kind = widget` + `protocol = wasm_v1`
  manifests, loads each entrypoint and registers the resulting widget host
  with `PluginManager`; invalid manifests/modules are logged and skipped.
  The legacy bare `<config>/wasm/` discovery remains for backward
  compatibility. Extension addons execute process actions; MCP is no longer part of the kernel.
- The base interface is now native: `src/tui/base/` implements the
  `xtop_widget_api::WidgetRenderer` contract under the widget name `base`,
  drawing header (host/OS/kernel/uptime/load), CPU per-core usage/temp/spark,
  memory/swap, network rates/IPs, disk space and top processes directly
  from sinf-backed `WidgetState` data. It stays readable at 40x8 and never
  needs a widget pack, plugin or WASM host. The minimal view renders `base`;
  fullscreen keeps its widget names and shows the existing "No widget
  registered" message when no addon provides one. Tests cover tiny sizes,
  empty state and the key labels/metrics.
- The base build is minimal but includes the addon-widget reader:
  `Cargo.toml` uses `default = []`, and the compiled-in base pack is an
  internal static registry with only `base -> crate::tui::base::render`.
  The native `base` renderer never uses WASM; the built-in WASM host only
  hosts widget addons. `xtop-widgets` and the optional
  `xtop-widget-blocks` pack (feature, dependency and catalog row) were
  removed. A fresh build ships the native `base` widget, one embedded
  layout (`Base`), the embedded `x` theme and the WASM widget-addon host;
  widget packs, plugins, effects and extra layouts/themes remain addons.
- Internalized the layout model/loader into `core/layout`; xtop no longer
  needs the external `xtop-layout` crate.
- Final decoupling: internalized the WASM widget host and draw-list replay
  into `core/addons/wasm/` (host, guest, tests, replay and state), replaced
  `xtop_wasm_contract` with `xtop_addon_api::widget` and `xtop_widget_replay`
  with the internal replay module, and added `wasmi = "2"` plus a `wat = "1"`
  dev-dependency. Bootstrap loads `kind = widget` / `protocol = wasm_v1`
  addons through the internal `load_wasm`, keeps legacy `wasm/` discovery,
  and no longer registers external helper-process widgets or a compile-time
  samurai plugin. Removed the remaining ecosystem dependencies
  (`xtop-extension-api`, `xtop-extension-mcp`, `xtop-plugin-samurai`,
  `xtop-effect-api`, `xtop-effect-fade`, `xtop-plugin-wasm`,
  `xtop-plugin-external`), all optional features (`default = []`) and every
  `[patch]` section. Deleted `core/state/extension_host.rs`, removed the `xtop mcp`
  an explicit addon/runtime-pending stub, and kept the effect host on
  installed addons only. Docs, help and completions no longer describe the
  removed compile-time features; `cargo tree` contains only the published
  API crates plus `xtop-addon-api`.
- The embedded layouts are limited to one built-in layout:
  `bootstrap::base_layout_defs` builds `Base` as a single `base` widget node
  and `bootstrap::load_layout_defs` merges downloaded/user layouts on top
  (they override by name, with the embedded layout first/fallback). The
  base ships only the `x` theme and never removes user themes. Dashboard and
  the Detail presets are catalog addons; other widget names stay unresolved
  until a widget addon or plugin provides them (plugin widgets keep
  precedence).
- Updated the CLI tests and docs for the minimal base: `xtop plugin list`
  reports no compiled-in plugins; the CLI is the agent interface
  status, and more themes/layouts are documented as catalog addons.
- Moved composition from `core/bootstrap.rs` to the root `src/bootstrap.rs`;
  `core` no longer references concrete providers, plugins, extensions or
  effects.
- Broke the `core::state` <-> `core::plugins` cycle: `PluginManager` methods
  take `&mut dyn HostState`, and the `HostState`/`ExtensionHost` impls for
  `AppState` live in `core/state/{host,extension_host}.rs`.
- `CompositeProvider::snapshot` now overlays empty `disk_io`, `batteries`,
  `gpus` and `sys_info` from extra providers.
- `SinfProvider::try_new()` returns errors that bootstrap and the CLI
  propagate; `new()` is tests-only. Shared process filtering and sorting
  moved to `core/state/process_query.rs`.
- CI and the release gate run cargo with `--locked` (the committed
  `Cargo.lock` is authoritative) on an ubuntu/macos/windows matrix; the
  release smoke test runs `status --json`. The audit adds
  `plugins -> state = 0`, concrete adapters in `core = 0` and OS api/cfg
  outside platform = 0, and warns above 250 lines while failing above 500.
- Split the widgets, plugins and api production files (at most 300 lines,
  tests separated): WASM contract modules, guest payload caps, no guest
  `Process.environ`, a golden contract fixture, an exhaustive destructuring
  guard and a per-module api model.
- Split `core/state/app.rs` into `state/app/{mod,plugins,settings,tick,processes,ui}.rs`;
  `AppState`'s public API and behavior are unchanged.
- Moved the plugin manager tests to `core/plugins/manager_tests.rs` and the
  contrast engine tests to `core/theme/contrast_tests.rs`, keeping both
  production files under 300 lines.
- Split the CLI command surface into focused modules: `update/`
  (options, medium, plan, execute, version, platform), `status/section.rs`
  plus `status/print/` renderers, `monitor/` (status/process JSON, report
  and table formatting), `help/` (theme, layout, config, addon) and
  `dev/widget/install/` (source, manifest, pack table, tests).
- Added `cli::platform` (signal handling and path helpers) and
  `cli::format` (byte/uptime/JSON/finite helpers); `update/platform/` now
  owns installer choice, version flags and elevation per OS.
- Self-update no longer writes `/tmp/xtop-update-<pid>.(sh|ps1)`: the
  installer is streamed into `bash -s -- ...` or `powershell -Command -`
  on stdin. Windows elevation failures now ask for an elevated terminal
  instead of spawning `sudo`, and the release 404 path uses a typed error.
- Plugin/widget installs share URL, path, crate-name, TOML-quoting and
  clone helpers, use unique temp clones, expand `~` via `HOME` or
  `USERPROFILE`, and recognize Windows drive/UNC paths.
- Replaced `tests/cli.rs` with a `tests/cli/` suite split by area and a
  shared catalog fixture builder; CLI behavior and JSON keys are unchanged.
- Replaced the kernel `sysinfo` dependency with `sinf` and renamed the
  provider area to `core/providers/sinf` (`SinfProvider`).
- Moved CPU governor/per-core temperature/package power to
  `System::cpu_details()`, GPU identity/usage/memory to `sinf::gpu::Gpus`,
  mount options to `Disk::mount_options()`, interface addresses to
  `NetworkData::ip_networks()` and user names to `sinf::user::Users`; the
  platform probes remain as fallbacks.
- Split `core/providers/sinf` into a small-file tree: `provider/`
  (construction, refresh, rates, queries, snapshot and the trait impl) and
  `provider/details/` (common, memory, disks, disk usage, networks,
  processes), with every file at or under 100 lines. GPU/disk-I/O mapping
  moved under `provider/snapshot/`, `sysinfo.rs` became `system_info.rs`,
  and `sinf::platform` is now crate-private.
- Extended data no longer fabricates rows: process details only include
  processes actually collected within the detail budget, and
  `SystemDetails.memory` is `None` unless sinf reports meaningful extended
  memory. Per-CPU details now match on `cpu_index`.
- Cached batteries (15 s), the macOS mount-options fallback and the native
  GPU fallback (30 s) so `snapshot()` stays cheap; the mount-options
  fallback only runs when sinf supplied no options. Desktop/shell probes
  moved to `platform/shared/env.rs`, and the unused `windows-sys` features
  plus the dead Windows wide-string helper were removed.
- Moved the OS-specific TUI terminal code under `tui/platform/` (`unix`,
  `windows`, `fallback`); `tui/terminal.rs` is now a `cfg`-free facade.
- Pruned the platform probes: sinf covers CPU details, interface IPs,
  thread counts, mount options on Linux/Windows and user names, so only
  batteries (Linux/macOS/Windows), the shared nvidia-smi GPU fallback plus
  Linux sysfs, macOS mount options and the Windows SID→RID user mapping
  remain.
- Reduced the `core/providers/sinf/platform/` tree to `mod.rs`, `shared/`,
  `linux/`, `macos/`, `windows/` and `fallback.rs`.
- Fixed process start times (sinf reports epoch seconds) and network/disk
  counters (cumulative `total_*` vs per-refresh deltas), restoring real
  throughput rates.
- Added `SystemSnapshot::details` (`SystemDetails`) with extended memory
  (buffers/cache/shared/slab, PSI, zram, NUMA), disk (kind, inodes, SMART
  health, partitions), network (MAC, wireless SSID/signal) and per-process
  (I/O, priority/nice, affinity, security context, cgroup limits, TCP
  usage, thread kind, open files, namespaces) data.
- Added the `xtop hardware` and `xtop connections` commands, `status routes`
  and `status dns` sections, and extended `status`/`processes` JSON.
- Kept the per-tick process refresh bounded: no root or per-process GPU
  accounting, scalar details limited to the top 50 processes and TCP/open
  file details to the top few.
- The TUI memory, network and storage widgets now surface page cache/PSI,
  wireless SSID/signal and disk kind/inode usage when available.
- Added addon verification fixtures for a source `process_json_v1` plugin,
  an effect `frame` patch and a `wasm_v1` widget module that is installed,
  loaded and executed. CI is green (118 tests before the native-base
  changes), and the plugin WASM host was inspected successfully with the
  cached example module.
- The kernel dependency surface is now the runtime stack (`sinf`, `ratatui`,
  `crossterm`, `anyhow`, `serde`, `serde_json`, `sha2`, `toml`, `wasmi`,
  `libc`/`windows-sys`) plus `xtop-plugin-api 0.1.1`,
  `xtop-widget-api 0.1.1` and `xtop-addon-api 0.1.1`; `cargo tree` contains
  no ecosystem implementation, layout or WASM helper crate and
  `default = []`.
- Publication: `xtop-plugin-api 0.1.1` and `xtop-widget-api 0.1.1` are on
  crates.io, and `cargo publish --dry-run -p xtop-addon-api` passes. The
  `xtop-cli 0.1.2` dry-run currently fails only because `xtop-addon-api
  0.1.1` is not yet published; after the addon contract is published,
  `xtop-cli 0.1.2` is the only remaining publish.

## [0.1.1] - 2026-11-21

- Split the kernel into core, cli and tui layers with unix, windows and
  fallback terminal backends.
- Added external theme and layout assets, the catalog downloader, addon
  management and the installable Process Tree layout.
- Added the interactive command bar, plugin enable/disable persistence,
  headless status/processes/watch commands, info/doctor, completions and
  self-update with installation-medium detection.
- Updated GPL-3.0-or-later licensing, docs, tests and the structural audit.
- Fixed the command bar drawing over the live dashboard; it stays centered
  and now clears its frame and gives every list row an explicit background.
- Added focused `xtop status <section>` queries (including `memory`/`ram`)
  and a hierarchical help tree: the global help lists groups only, while
  `xtop status --help` and the group help pages list their own leaves.
- Unknown top-level flags now fail with a usage error instead of opening
  the interactive TUI.
- The interactive TUI now checks that stdin/stdout are TTYs before emitting
  escape sequences, rolls back a failed terminal entry, and restores the
  terminal on initialization or run-loop errors.

Security-hardening pass (release/v0.1.0 branch):

- Hardened `plugin install` / `widget install`: URL and crate-name validation,
  `--` before git URLs, TOML escaping, and source-name checks.
- Bounded Windows process/thread FFI reads to the kernel-provided buffer.
- `roadmap-sync` now opens a PR instead of pushing directly to `main`.

## [0.1.0] - 2026-09-04

Version policy note: the ecosystem stays early — everything is 0.1.0. The
entry below consolidates the post-refactor kernel work of this cycle
(theme format v2 + contrast engine, preset extras, sort direction,
role-colored chrome, ecosystem externalization, data surface, density and
legibility) into one cumulative list.

### Distribution and installation
- Prebuilt installers: `install-prebuilt.sh` and `install-prebuilt.ps1`
  download the release archive for the current platform, verify the release
  `SHA256SUMS` and, when cosign is available, the keyless signature bundle.
  Linux glibc/musl, macOS Intel/Apple Silicon and Windows x86_64 are covered.
- Tag-triggered release workflow (`.github/workflows/release.yml`): gate on
  tag ancestry and the crate version, six-target build matrix, archive
  validation, `SHA256SUMS`, cosign signature, provenance attestations and
  GitHub Release publishing.
- PR CI workflow (`.github/workflows/ci.yml`) runs the local gate and the
  structural audit.
- `scripts/audit.sh` budgets `platform/` trees separately from their parent
  area, so OS-specific probes do not consume the core area budget.
- `SECURITY.md` documents private reporting, the plugin capability model and
  release verification.
- `PKGBUILD` `pkgver` refreshed to the current commit count and hash.

### Kernel data surface
- Theme format v2: the 12 shipped theme files carry explicit
  `background`/`foreground` keys from the canonical owner palettes
  (legacy files fall back to slot0/slot7); seed bumped 4 → 5.
- Contrast engine (WCAG luminance): at load, text roles (fg, dim,
  accent, zebra, series marks) are normalized against the theme
  background with hue-preserving lifts when below floor; regression
  pinned (Paris fg is never palette[7] when it equals the background).
- Data surface: `CpuInfo.temp_c` (Linux coretemp probe fills per-core
  temps where unambiguous; macOS/Windows/fallback stubs return None) and
  bounded WidgetState histories for aggregate disk read/write rates and
  load average.
- `CpuInfo.frequency`, `.governor`, `.name` (provider.rs) and other
  collected metrics (state, run_time, threads, open files, disk bytes,
  exe_path, cmd, cmd_full, parent_pid) keep flowing through the snapshot
  for widgets and plugins.
- Dense widgets: boxes scale charts to full height; cpu per-core temp
  view (`show_temp`); memory available row; network/disk_io multi-row
  dual braille charts; new `summary` and `sensors` widgets (both packs);
  `detail_*` presets rebuilt as full-monitor pages with zero orphan rows
  at common sizes (tiling rules documented).

### Presets, chrome and layout extras
- The three preset extras are named `detail_*` (file names
  `detail_dashboard`, `detail_network`, `detail_processes`; display names
  `Detail Dashboard`, `Detail Network`, `Detail Processes`). Help overlay,
  docs, tests and comments updated; seed version bumped 3 → 4 so existing
  installs re-seed the renamed layout templates (old seeded files are left
  untouched, per the never-clobber policy).
- Layout presets as extras (DR-UX6): the kernel embeds the three reference
  preset layouts from `xtop-cli/layouts` after the seven mode-bound layouts;
  the layout cycling key reaches them in file order and wraps around, the
  command palette lists them by name, and first-run asset seeding copies
  them as editable templates (seed version 2 → 3).
- The UX-cycle design document is reworked into `docs/design.md`: a neutral
  statement of xtop's own design rules (theme roles, glyph sets,
  per-widget display options, minimum-width fallbacks, chart color rules,
  deferred features), with the recognized per-widget option keys
  cross-referenced to the widgets repo docs. All links updated.
- Kernel chrome polish (UX5 carry-over, gaps closed): the search overlay
  now draws its border with the configured `style.borders` glyph set like
  the help and palette popups; titles keep the accent role, separators the
  dim role, and no hardcoded double-line borders remain in kernel chrome.
- Sort-direction cycle and per-widget display options are carried over
  unchanged from the same cycle; widget-side rendering changes (visual
  language v2) land in the widgets repo changelog notes.

### Process sort, command palette, role colors
- Process sort direction: the sort key (`s`, configurable) alternates
  between flipping the order on the current column (boot default: CPU%
  descending, unchanged) and advancing to the next column (CPU% → Mem
  → PID → Name), which starts descending — one press flips `▲`/`▼`, the
  next press moves on. The order actually rendered honors the direction,
  and `process_sort_desc()` (new additive `WidgetState` method, default
  `false`) lets the processes widget draw the column marker.
- Palette "Sort" entry shows the current column with its direction marker.
- Role-colored kernel chrome (DR-UX3): new theme role accessors
  (`accent()` = slot 6, `dim()` = slot 8, documented in `docs/colors.md`);
  help overlay and search/palette popups use accent titles/borders, dim
  separators and the configured `style.borders` glyph set (help no longer
  hardcodes double-line borders); minimal-view gauges keep their role
  colors with the roles documented.
- Help overlay text updated: sort-direction behavior and the preset layouts
  are listed; the "Layouts" section reflects modes → presets → user
  layouts.

### Ecosystem externalization (monocrate cycle complete)
- The kernel is now a thin host over the externalized ecosystem. It
  consumes the contract crates from `xtop-cli/api` (`xtop-plugin-api`,
  `xtop-widget-api`, `xtop-extension-api`), the widget packs from
  `xtop-cli/widgets`, layouts from `xtop-cli/layouts`, the samurai plugin
  from `xtop-cli/plugins` and the MCP extension from `xtop-cli/extensions`
  as floating git dependencies with optional feature flags.
- Deleted the dead uncompiled `src/commands/plugins_dir_tmp/` leftover
  from the pre-monocrate layout. (Path spelled in scripts/audit.sh as the
  absence guard.)
- `rust-version = "1.87"` declared.

### Local-only CI
- The GitHub Actions CI workflow (`.github/workflows/ci.yml`) has been
  removed: gating is local only (`scripts/ci.sh`, `scripts/audit.sh`) and
  will not be re-enabled until the release pipeline is 100% ready.

### Contract consolidation
- `config::AlertThresholds` removed: the persisted config now uses
  `xtop_plugin_api::AlertThresholds` directly (identical JSON keys
  `cpu_high`/`mem_high`/`disk_high`; defaults 90/90/90 constructed at the
  config layer). Hand-marshalling bridge code deleted from
  `plugins/host.rs` and `state/widget_state.rs`.
- Plugin widget registrations use `xtop_plugin_api::PluginWidget`; the
  duplicated `PluginWidgetFn` alias in `ui/layout/engine.rs` is gone.
- Docker leftovers removed (`dockers: vec![]` assignment, `docker_info`
  composite forwarding) — the api model no longer carries Docker data.
- Plugin context reads are capability-gated and `Result`-typed upstream;
  consumers adapted.

### Themes
- `miami` is now embedded and seeded like the other 11 themes (12 JSONC
  theme files ship, all in `DEFAULT_THEMES`); seed version bumped to "2"
  so existing installs receive the new template.
- Theme docs/counts corrected everywhere (12 themes; `x` compiled in as
  the startup fallback).
- `theme::themes_dir()` routes through the platform-aware
  `config::config_dir()`, so themes live next to `config.json` and layouts
  on macOS/Windows too.

### Dependency refresh
- ratatui `0.29 -> 0.30.2` (`Layout::vertical`/`Layout::horizontal`
  builder API); crossterm aligned with ratatui's backend (single
  `crossterm 0.29` in the graph via `ratatui-crossterm`).

### New features
- Unknown widget names in the active layout produce a one-time stderr
  warning per name (`xtop: layout '<layout>' references unknown widget
  '<name>'`).
- Optional `effects` feature (off by default) wires the built-in
  `xtop-effect-fade` through the `effect` config key ("fade" activates the
  500 ms fade-in; absent/unknown disables). Builds without the feature
  carry zero extra dependencies.

### Docs and release plumbing
- `docs/` refreshed: configuration keys, plugin architecture (plugins as
  separate crates, `plugin list|install|scaffold` real behavior, MCP
  extension), multi-repo RFC status, feature/theme counts; `colors.md`
  moved under `docs/`.
- `docs/colors.md` palette role table corrected to actual code usage
  (slots 4/5 are the RX/TX read/write pair, not "storage/TX"); per-widget
  display options documented in `docs/customization.md`; layout
  counts/cycles updated across the docs.
- `install.sh` VERSION synced to the crate version; OpenSSL build-dep
  claims removed (the crate has no openssl dependency); `install.ps1`
  placeholder comment removed.
- Kernel `ROADMAP.md` synced with the implemented state (phases 4-6 and
  the R2/R3 refactor items); `scripts/audit.sh` extended with dead-dir and
  theme-seed gates.
- Crate version pinned to `0.1.0` (installer `VERSION` synced) per the
  ecosystem version policy: stay early, no more bumps.

### Runtime widget hosts (opt-in)
- New optional features `plugin-wasm` (sandboxed `.wasm` widgets via wasmi)
  and `plugin-external` (one helper process per widget over line-delimited
  JSON); both are non-default and absent from the `default` set, so the
  compiled-in plugin/pack system and a plain build are unchanged. Runtime
  widgets register through the plugin widget path (precedence over every
  pack), are discovered in `<config dir>/wasm/` and `<config dir>/external/`
  (`XTOP_WASM_DIR` / `XTOP_EXTERNAL_DIR`) and are referenced in layouts by
  the manifest `name`.
- Hosts and shared crates live in `xtop-cli/plugins` (`xtop-plugin-wasm`,
  `xtop-plugin-external`, `xtop-wasm-contract`, `xtop-widget-replay`,
  `xtop-wasm-guest`) and are consumed as git dependencies, so a clean clone
  builds without sibling checkouts.
- Installers can enable the hosts: `install.sh --with-runtime-widgets` and
  `install.ps1 -RuntimeWidgets` pass `--features
  plugin-wasm,plugin-external` to the build; the default install stays
  unchanged.
- `--all-features` now also enables the runtime hosts (wasmi plus process
  spawning); `docs/installation.md` states this.
- Docs: `docs/customization.md` and `docs/plugin.md` gained a "Runtime
  Widgets" section; `docs/multi-repo.md` integration modes updated. The
  rationale is recorded as ADR-001 in the plugins repo
  (`plugins/docs/decisions.md`).

### Theme switching from the CLI
- `xtop --ct <theme>` changes the active theme from the command line and
  persists it to `config.json`; a running instance follows the change live
  (the TUI run loop polls the persisted theme at tick boundaries), so
  external themers such as a Hyprland theme switcher can drive it without
  IPC. Unknown names fail with the list of available themes
  (`src/commands/theme.rs`, `docs/usage.md`, `docs/customization.md`).

## Earlier history

### [0.0.1] - 2026-06-18

#### Config: Persistencia de Layouts Personalizados
- `Config` ahora tiene campo `layout_name` que almacena el nombre del layout seleccionado (soporta layouts mas alla de los 7 built-in `LayoutMode`)
- En configuraciones existentes, `layout_name` es opcional (`#[serde(default)]`) y se usa como respaldo `layout_mode`
- `save_config` guarda el nombre del layout actual por su indice en `layout_defs`, permitiendo restaurar layouts personalizados al reiniciar
- `AppState::new` prioriza `config.layout_name` si no es vacio, con fallback a `layout_index_from_mode`
- Config se guarda automaticamente al seleccionar tema o layout desde la paleta de comandos

#### Paleta de Comandos: Soporte macOS
- Agregada ruta directa para `ctrl+p` en el bucle de eventos, independiente del sistema de keybindings (soluciona problemas donde crossterm reporta la tecla con distinto casing o el keybinding no se resuelve)
- `key_event_to_str` aplica `to_ascii_lowercase()` al caracter cuando Ctrl esta activo, normalizando `"ctrl+P"` a `"ctrl+p"`
- Agregado `"ctrl+P"` como variante alternativa en el keybinding por defecto
- Debug output de teclas en compilaciones debug (`cargo build` sin `--release`) para diagnosticar problemas: `[key] 'ctrl+p'`

#### Plugins: Seguridad y Arquitectura
- `PluginContext` ahora verifica capabilities antes de ejecutar acciones sensibles: `kill_process`, `set_alert_thresholds`, `set_theme_by_name`, `set_layout_by_name`, `set_update_interval` requieren `KillProcesses` o `ModifyConfig` segun corresponda
- `PluginCapability::Custom` migrado de `&'static str` a `String` para flexibilidad
- `PluginManifest` usa `String` en vez de `&'static str`, permitiendo plugins que generen metadata dinamicamente
- `#[non_exhaustive]` agregado a `PluginCapability` para evolucion segura del enum

#### PluginManager: Robustez
- `with_plugin_manager_mut()` reemplaza el patron inseguro `take()` + `Some()` que podia perder el manager si una ruta de error no lo restauraba. Todos los callers migrados: `on_tick`, manejo de teclas, shutdown, y MCP server
- `register()` ahora devuelve `Result<(), PluginError>` en vez de `Result<(), String>`, consistente con el resto del sistema
- Metodo `build_context()` elimina la duplicacion de construccion de `PluginContext` en 5 metodos distintos
- `data_dir` del plugin ahora apunta al directorio del plugin (`plugins/<id>/`), no a `plugins/<id>/config.json`

#### Capabilities: Validacion Real
- `collect_widgets()` solo acepta widgets si el plugin declara `RenderWidgets`
- `collect_data_providers()` solo acepta providers si el plugin declara `ReadSystemInfo`
- `PluginContext` inyecta las capabilities declaradas y verifica en cada metodo sensible

#### MCP Server
- Migrado de `take()`/`Some()` a `with_plugin_manager_mut()` para seguridad
- Eliminado doble `tick_all()` innecesario en el handler de herramientas

#### Sistema de Providers
- `SystemDataProvider` ahora tiene metodo `add_extras()` con default no-op, eliminando la necesidad de `downcast_mut::<CompositeProvider>()`
- `kill_process()` verifica que el UID del proceso coincida con el usuario actual antes de enviar SIGTERM
- Limite de procesos configurable via `SysinfoProvider::max_processes` (default 200)
- Eliminados `NoopBatteryProvider`, `NoopGpuProvider`, `NoopDockerProvider` — codigo muerto no utilizado

#### Sentinel: Calidad de Datos
- Migracion completa de construccion manual de JSON (`format!` con strings escapados) a `serde_json::json!()` — elimina riesgo de inyeccion JSON y corrupcion por caracteres especiales

#### TUI
- `LayoutConstraint::Fill` mapeado correctamente a `ratatui::Constraint::Fill(1)` en vez de `Min(0)`

#### Infraestructura
- `config_dir()` centralizada en `xtop_core::infrastructure::config::config_dir()` — eliminada duplicacion en 5 modulos
- CI workflow creado en `.github/workflows/ci.yml`: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`

### [0.2.0] - 2026-06-03

#### Refactorizacion Total del Proyecto
- Migrado a workspace multi-crate: `xtop-core`, `xtop-tui`, `xtop-cli`
- Eliminado el monolito `src/` — ahora cada capa vive en su propio crate
- Eliminadas 5 dependencias muertas: `serde`, `serde_json`, `clap`, `chrono`, `tokio` (se redujo de ~84 a ~55 crates)
- Eliminado codigo muerto: `InputMode`, `show_help`, `swap_history`, `process_table_state`, `graph_colors()`
- Eliminados todos los `#[allow(dead_code)]`

#### Nueva Arquitectura Hexagonal
- Capa de Dominio (`xtop-core/domain/`): modelos de datos puros + trait `SystemDataProvider`
- Capa de Aplicacion (`xtop-core/application/`): `AppState`, `MetricsHistory` (con `VecDeque`), `LayoutMode`, `EffectiveLayout`
- Capa de Infraestructura (`xtop-core/infrastructure/`): `SysinfoProvider`, `theme_loader`, `config`, providers stub
- Capa de Presentacion (`xtop-tui/`): terminal, render widgets separados, format helpers
- Binary (`xtop-cli/`): entry point con inyeccion de dependencias

#### Layout Responsive
- `detect_effective_layout(width, height, mode)` adapta el layout automaticamente:
  - **Dashboard** (>100x30): layout completo 2-columnas
  - **Compact** (>80x24): mas compacto
  - **Vertical** (<80): todo apilado
  - **Minimal** (<60 ancho o <18 alto): solo CPU + Mem + procesos
  - **Too Small** (<40x8): mensaje de advertencia

#### Nuevos Layouts (7 modos, ciclo con `l`)
| Modo | Descripcion |
|------|-------------|
| Dashboard | Default, 2-columnas con graficos |
| Vertical | Apilado, para terminales estrechas |
| Horizontal | 4 columnas: CPU/Mem/Storage/Network |
| CPU Focus | CPU grande + procesos |
| Memory Focus | Memoria grande con chart + procesos |
| Network Focus | Network + Disk I/O lado a lado + procesos |
| Process Focus | Stats pequenos + procesos maximizados |

#### Full Screen (`f` / `F`)
- `f` activa/desactiva modo fullscreen
- `F` cicla entre widgets (CPU, Memory, Storage, Network, Processes, Disk I/O, GPU, Battery, salir)
- Widget seleccionado ocupa toda la terminal (menos header)

#### Busqueda de Procesos (`/`)
- Filtrado en tiempo real por nombre de proceso
- `Enter` confirma el filtro, `Esc` cancela, `Backspace` borra
- Overlay centrado con indicador `/query_`

#### Ayuda en Pantalla (`?`)
- Muestra todas las keybindings disponibles
- Cierra con `Esc` o `?` otra vez

#### Nuevas Metricas
- **Disk I/O**: velocidad de lectura/escritura por disco (bytes/s) con widget dedicado
- **Per-interface Network**: RX/TX y velocidad por interfaz de red
- **GPU**, **Battery**, **Docker** stubs preparados para implementacion futura

#### Alertas por Threshold
- **CPU > 90%**: color cambia a rojo
- **Memoria > 90%**: color rojo + icono de advertencia en el titulo
- Thresholds configurables en `AlertThresholds` (cpu_high, mem_high, disk_high)

#### Mejoras de Codigo
- `Vec` + `remove(0)` reemplazado por `VecDeque` con `pop_front()` (O(1))
- Helper `format_bytes()` elimina repeticion de `1024.0 / 1024.0 / 1024.0`
- Helper `format_uptime()` para formato legible de tiempo activo
- `MetricsHistory::set_max_points()` para configurar puntos del historico

#### Configuracion Persistente
- `~/.config/xtop/config.json`: guarda tema, layout, intervalo, history_points, alerts
- `~/.config/xtop/themes/*.json`: temas personalizados por el usuario
- Guardado automatico al salir con `q`
- Temas built-in (13) se fusionan con temas personalizados

#### Tests
- 39 tests unitarios (de 0): layout detection, history, themes, format helpers, config
- CI workflow `.github/workflows/ci.yml`: check, fmt, clippy, test, build

#### Keybindings Completos
| Tecla | Accion |
|-------|--------|
| `q` | Salir (guarda config) |
| `?` | Ayuda |
| `t` / `T` | Siguiente/anterior tema |
| `l` | Siguiente layout |
| `f` / `F` | Toggle fullscreen / ciclar widget |
| `/` | Buscar procesos |
| `Esc` | Cancelar busqueda / cerrar ayuda |
