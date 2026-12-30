# Xtop architecture

This document is the source of truth for the structure of the xtop kernel:
its layers, extension boundaries and the rules every source file follows.
It describes the code that exists today and the structure new code must keep.

Related documents:

- `context/xtop/architecture.md` — derived workspace context; it mirrors the
  rules in this file.
- `docs/design.md` — visual design language and widget display rules.
- `docs/core.md` — runtime details for providers, state, addons and layouts.

## 1. System shape

The kernel is a single Cargo package (`xtop-cli`) with one library
(`src/lib.rs`) and one binary (`src/main.rs`). `main` only forwards to
`xtop::cli::run()`.

The kernel links exactly two protocol-only API crates:

- `xtop-addon-api` (`0.0.1`) owns the shared data model, addon
  manifests/kinds/protocols (`process_json_v1`/`wasm_v1`), process requests,
  effect frame types and widget wire types;
- `xtop-layer-api` (`0.0.1`) owns layer manifests, scenes, `Draw` ops,
  actions, config/state schemas, layer requests/responses and the generic
  runtime-provider bridge; it depends on `xtop-addon-api` for the model.

There are no internal copies of these public protocols. The kernel keeps
only its own internal interfaces: the plugin-host interfaces in
`core/plugins/runtime/` and the native pack render interface in `core/pack/`.
The four older author crates (`xtop-plugin-api`, `xtop-widget-api`,
`xtop-effect-api`, `xtop-extension-api` at `0.1.1`) stay published as legacy
SDKs and are not kernel dependencies.

Other facts:

- no `wasmi`/`wasmtime` in the kernel; metrics come from `sinf 0.1.3`;
- the base UI is the native Rust pack (`base` plus the historical widgets);
- plugins, effects and extensions are runtime `process_json_v1` addons;
- widgets are runtime `wasm_v1` addons served by the optional `wasm`
  runtime-provider layer (`xtop layer install wasm`), and override native
  widgets by name when present; without the provider they are skipped with an
  install hint.

The top-level dependency direction is fixed:

```
core  <-  tui
  ^
  |
 cli  (the only cli -> tui edge is cli/commands/tui.rs)
```

`core` never imports `cli` or `tui`. `tui` never imports `cli`. The CLI reaches
the TUI only through `cli/commands/tui.rs`. New source code belongs to an
existing area unless a documented architecture change adds one.

## 2. Source file rule: maximum 100 lines

### 2.1 Scope and counting

Every hand-written source file under `src/`, `tests/` and the kernel's
scripts/installers must have a maximum of **100 lines**. This includes Rust
files, shell/PowerShell scripts and any future compiled source language.

For this rule, a line is a physical line reported by `wc -l`: comments,
attributes, blank lines and inline tests count. The limit is deliberately on
the whole file, not only executable statements.

Out of scope for this rule:

- documentation (`*.md`), manifests (`Cargo.toml`), lockfiles and JSON/JSONC
  assets;
- fixtures and binary test data (`tests/fixtures/`, fixture JSON/sh files);
- generated or vendored source files.

Installer and helper scripts (`install*.sh`, `install*.ps1`,
`uninstall*.sh`, `uninstall*.ps1`, `scripts/**/*.sh`, `scripts/**/*.ps1`)
are in scope; multi-file installers bootstrap their helpers so the documented
`curl | bash` and `irm | iex` invocations keep working.

The rule applies to the `xtop` kernel first. Other repositories in the
organization may adopt the same rule with their own architecture document and
gate; it is not enforced across repositories from this document alone.

### 2.2 Splitting procedure

When a source file exceeds 100 lines:

1. Create a directory named after the file's responsibility or feature, in
   `snake_case`.
2. Move the file to `<feature>/mod.rs`. The `mod.rs` is only the module entry
   point: module declarations, re-exports and minimal glue.
3. Move the implementation into files inside `<feature>/`, each named for its
   sub-responsibility (`render.rs`, `parse.rs`, `state.rs`, `rows.rs`,
   `chart.rs`, …).
4. If any of those files still exceeds 100 lines, repeat the same operation
   recursively: turn it into `<feature>/<subfeature>/mod.rs` plus files inside
   that directory.
5. Stop only when every file in the subtree has at most 100 lines.

The directory is the feature; the files are its parts. Do not leave a large
file next to a directory just to avoid the move, and do not keep both
`feature.rs` and `feature/` as competing module shapes: once a file needs a
directory, use `feature/mod.rs`.

### 2.3 Tree example

Before: `src/tui/api.rs` has more than 100 lines and mixes request parsing,
response encoding and dispatch. It is split into a directory named for its
responsibility:

```text
src/tui/
├── mod.rs
├── api/
│   ├── mod.rs          # module declarations and pub use only
│   ├── request.rs      # request parsing
│   ├── response.rs     # response encoding
│   └── dispatch/       # dispatch.rs was also over 100 lines
│       ├── mod.rs      # dispatch entry point and re-exports
│       ├── get.rs      # GET routes
│       └── post.rs     # POST routes
├── screen/
│   ├── mod.rs
│   ├── layout.rs
│   └── fullscreen.rs
└── packs/
    ├── mod.rs
    ├── cpu/
    │   ├── mod.rs
    │   ├── render.rs
    │   ├── rows.rs
    │   └── chart/
    │       ├── mod.rs
    │       └── engine.rs
    └── header/
        ├── mod.rs
        └── render.rs
```

The recursion is the important part: `api.rs` became `api/`, then
`api/dispatch.rs` (still over 100 lines) became `api/dispatch/` with its own
`mod.rs` and files. `mod.rs` keeps the old module path working through
re-exports, so callers keep using `crate::tui::api` and no public API is
broken by the split.

### 2.4 Naming and module rules

- Directory and file names describe a responsibility or feature, not an
  implementation accident. Avoid `part1`, `part2`, `misc`, `utils`, `helpers`
  and `common`; use the domain name (`parse`, `render`, `dispatch`, `rows`,
  `chart`).
- `shared/` is reserved for code genuinely shared by several features. A
  feature with one consumer lives with that consumer.
- `mod.rs` contains declarations and re-exports. Logic belongs in a named
  file next to it; a `mod.rs` that grows past 100 lines is split like any
  other file.
- Splitting is a module refactor, not a packaging change: do not add a crate,
  a dependency or a new public API just to split a file. Preserve existing
  module paths with `pub use` from the new `mod.rs`.
- Imports name the full module path. Use `crate::...` for cross-area imports
  and `super::...` for siblings inside the same feature; do not rely on a
  crate-root module name that only existed before splitting.
- Tests follow the same 100-line limit. Keep them next to the feature in a
  `tests/` subdirectory or a `tests.rs`/`tests/mod.rs` entry; split them by
  scenario (`tests/render.rs`, `tests/options.rs`, …) when they grow. Fixture
  data files are excluded from the limit.

### 2.5 Enforcement and migration

The structural gate is `scripts/structure.sh`; `scripts/audit.sh` invokes it
with the rest of the kernel checks. It checks every in-scope file against the
100-line limit and fails CI when a file outside the explicit allowlist
exceeds it or when an allowlist entry is stale (file missing or now
compliant).

Existing files over the limit were migration debt tracked in
`scripts/structure-allowlist.txt` (one path per entry, with a reason). The
allowlist only shrinks and is now empty: every in-scope file is at 100 lines
or fewer. New files must start at 100 lines or fewer, and any change that
pushes an existing file over the limit must split that file in the same
change. Do not add allowlist entries.

Migration was done feature by feature, keeping tests and CI green and
preserving module paths; the kernel's module map in the workspace context
document mirrors the resulting tree.

### 2.6 Review checklist

- The file is at most 100 physical lines, or is listed in the migration
  allowlist with a reason.
- The directory tree matches responsibility/feature names; `mod.rs` is an
  entry/re-export layer, not the implementation dump.
- Public module paths and re-exports still resolve.
- Tests are split with the feature and remain green.
- No new crate, dependency or public API was introduced just to satisfy the
  line limit.

## 3. Layers and runtime providers

Layers are first-class capabilities separate from addons. A layer is a
persistent process (native binary or WASM guest served by a provider) that
speaks line-delimited JSON with `describe`, `render`, `command` and
`shutdown` operations from `xtop-layer-api`. The kernel keeps its layer host
and installer in `core/layers/`, drives the active layer in
`tui/layers/` (declarative scene renderer plus the controlled `Draw`
escape), and exposes `xtop layer install|list|use|remove|info|run|config`
plus direct `xtop <layer> ...` commands with English `--help` at every
level.

The built-in `system` layer keeps the native pack and JSONC layouts.
External layers install under `<config>/layers/<name>/` from the
`xtop-layers` catalog, a local path or a git URL, or as a prebuilt binary
(`--binary`, `--manifest`, `--sha256`). The `wasm` provider layer declares
`provides: ["wasm"]` and `guest_runtime`; the kernel's generic provider
bridge routes `wasm_v1` widgets/addons and `runtime: wasm` layers through it.
Without the provider those guests do not run and the kernel prints the
`xtop layer install wasm` hint.
