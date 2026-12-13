# Multi-repo architecture (xtop-cli org)

> Status: **live** (updated 2026-12-11). This document is the ecosystem
> architecture RFC location: it describes how the xtop-cli organization is
> split into repos, how the pieces depend on each other, and where the design
> is headed. Detailed per-area docs live in each repo's `docs/` folder; the
> push order and milestone state live in the kernel repo's `ROADMAP.md`.

## Organization

| Repo (xtop-cli) | Role | Content |
|---|---|---|
| `api` | **Contracts** | workspace with the four author-facing contract crates: `xtop-plugin-api` (data model, plugin/host traits, `AlertThresholds`, `PluginWidget`), `xtop-widget-api` (pack registration + glyph helpers), `xtop-effect-api` (frame effects) and `xtop-extension-api` (extension protocol). All are published at `0.1.1`; the runtime addon protocol no longer lives here |
| `xtop` | **Kernel** | the app: one library plus one binary, `src/` split into `core` (config, providers, state, theme, plugins, internal layout and the external `xtop-wasm-host` client), `cli` (dispatch and commands) and `tui` (rendering, input, platform terminal backends). Self-contained: no `xtop-*` crate dependencies and no `wasmi` |
| `widgets` | **Renderers** | compile-time reference packs against `xtop-widget-api` (legacy host embedding; the standard kernel does not link these crates and compiles its own native pack with `base` plus the nine historical renderers). Runtime widget addons are `wasm_v1` modules installed with `xtop widget install` and override pack renderers by name |
| `layouts` | **Arrangement** | layout JSONC assets: `layouts/default/` (10 JSONC files, catalog addons) and `layouts/custom/` (community catalog assets); the historical `xtop-layout` crate is unpublished and not a public API. The model, JSONC loader and layout modes live in the kernel's `core/layout`, which embeds only its native `Base` layout |
| `plugins` | **Functionality** | legacy compile-time plugin implementations against `xtop-plugin-api` (samurai), the external `xtop-wasm-host` helper source (`xtop-plugin-wasm`), the legacy helper-process host (`xtop-plugin-external`), the guest SDK (`xtop-wasm-guest`) and the shared `xtop-wasm-contract`/`xtop-widget-replay` crates. The kernel keeps a local client and replay copy |
| `extensions` | **Kernel hooks** | the legacy standalone MCP server against `xtop-extension-api`; runtime extension addons are `process_json_v1` processes installed with `xtop extension install`. The kernel does not host server-style extensions |
| `effects` | **Animation** | the legacy compile-time fade reference against `xtop-effect-api`; the kernel selects runtime `process_json_v1` effect addons installed with `xtop effect install` only |

Local development layout (sibling checkouts in one folder, as in this
workspace):

```
<workspace>/
  api/  xtop/  widgets/  layouts/  plugins/  extensions/  effects/
```

## Dependency principle: author contracts in `api`, kernel self-contained

The sibling repos depend only on the contract crates in `api` — never on the
kernel — so every repo compiles standalone. The kernel keeps internal copies
of the same shapes and does not link the api crates:

```
                ┌────────────┐
                │    api     │  published author contracts
                └─────┬──────┘
          ┌───────────┼───────────────┬──────────────┐
          ▼           ▼               ▼              ▼
   ┌───────────┐ ┌───────────┐ ┌────────────┐ ┌──────────────┐
   │ widgets/  │ │ effects/  │ │ layouts/   │ │ plugins/     │
   │           │ │           │ │ extensions │ │ (plugins)    │
   └───────────┘ └───────────┘ └────────────┘ └──────────────┘

   ┌──────────────────────────────────────────────┐
   │ xtop kernel: internal copies + external host │
   └──────────────────────────────────────────────┘
```

- **`api`**: pure types + protocols (manifests, capabilities, errors,
  snapshot model, provider/widget/extension/effect contracts). Depends only
  on `ratatui`/`serde`. The four crates are published at `0.1.1` as the
  contracts for external authors.
- **`xtop` kernel**: runs the ecosystem — implements the internal
  `HostState` / `WidgetState` copies for its live state, runs
  `PluginManager` and the composite provider, renders layouts by resolving
  widget names through its compiled-in native pack (runtime widgets and
  plugins override by name), drives the external `xtop-wasm-host` helper and runtime
  effect addons. It links no `xtop-*` crate and no implementation crate.
- **`widgets` / `layouts` / `plugins` / `extensions` / `effects`**: consume
  the `api` types; each repo compiles standalone and never depends on the
  kernel.

## Integration modes

| Level | Mechanism | Use |
|---|---|---|
| Runtime install | the typed `xtop plugin` / `xtop effect` / `xtop widget` / `xtop extension` `install` groups (build and install under the config root; `--binary` for precompiled entrypoints; validate the manifest kind) | First steps with a plugin, effect, widget or extension repo |
| Runtime addons (today) | `process_json_v1` plugin/effect/extension addons in `plugin/<id>/`, `effect/<id>/` and `extension/<id>/`; external `xtop-wasm-host` helper for `wasm_v1` widget addons in `widget/<id>/` (legacy bare `wasm/`) | Third-party code without recompiling the kernel — see `customization.md` ("Runtime Widgets") |
| Runtime (future, RFC) | extension hosting and binary/ABI discovery of `xtop-plugin-*` / `xtop-effect-*` / `xtop-extension-*` in config dirs + `XTOP_*_DEV_DIR` | Third parties without recompiling — see the kernel ROADMAP §7 deferred list |

The kernel never requires any external repo at runtime. It links no
`xtop-*` crate and no implementation crate; the data model, render contract
and addon JSON protocol are kernel-local copies. A clean build has no git
dependencies or local patches; the internal layout loader and the external
`xtop-wasm-host` helper replace the former `xtop-layout`, `xtop-plugin-wasm`
and `xtop-widget-replay` dependencies. Widget pack crates are compile-time
reference sources and never part of the base build; the kernel's native pack
lives in its own `src/tui/packs/` tree, and runtime widgets are `wasm_v1`
addons that override pack renderers by name.

## Development flow

The kernel has no path dependency on the sibling `api` checkout: it does not
consume any api crate. Contract work in `api` targets external authors, and
the kernel copies are kept in sync by shape, not by Cargo. The kernel
manifest has no `[patch]` sections or git dependencies.

## Why the split exists

The kernel was originally a workspace of kernel-owned crates
(`xtop-core`/`xtop-tui`/`xtop-cli`), then a monocrate with plugins inside;
its current single-package layout keeps the same separation as module
layers (`core`/`cli`/`tui`) without splitting the Cargo package.
Each customization axis grew into its own repo so that:

- a contributor can ship a runtime widget addon, layout, plugin, extension
  or effect without touching the kernel code base;
- every sibling repo compiles against the api contracts alone (testable in
  isolation, no kernel import);
- the kernel stays a thin host: its internal copies define the host side,
  while its native pack renders the historical widget names and optional
  runtime widget addons, layouts and other addons come from the ecosystem.

Single-source rules that keep the split honest (see the root ROADMAP
"decisions" section):

- the author-facing metrics model and plugin protocol live in
  `xtop-plugin-api`; the kernel keeps an internal copy of the same shapes;
- widget registration and glyph/style mapping live in `xtop-widget-api`
  (the plugin-side widget is `xtop_plugin_api::PluginWidget`); the kernel
  keeps an internal render-contract copy;
- ecosystem constants live at the producer (each addon exports its own id
  and action names in its manifest).

## Phases

1. **F0 (done)**: org `xtop-cli`, repos created, local clones in one folder.
2. **F1 (done)**: `api` contract crates extracted from the kernel's domain
   model; kernel + siblings consume them.
3. **F2 (done)**: plugin implementations moved to the `plugins` repo;
server-style extensions moved to `extensions`.
4. **F3 (done)**: `effects` workspace with frame effects.
5. **F4 (done)**: extension host contract + process-action extension
   addons.
6. **F5 (done)**: the kernel vendors the layout loader and internalizes the
   data model, render contract and addon protocol; the WASM sandbox moved to
   the external `xtop-wasm-host` helper. All compile-time ecosystem
   dependencies, features and patches are removed, and the kernel links no
   `xtop-*` crate.
7. **F6 (done for releases)**: the four api crates are published at `0.1.1`
   and the kernel package `xtop-cli 0.1.2` is published on crates.io
   (branch `release/v0.1.2`, 2026-12-11; `release/v0.1.1` is the historical
   base). Remaining API pinning and CI items stay tracked in the kernel
   ROADMAP §6/§7.

## Open RFC topics

- Runtime dynamic discovery (ABI or directory-based loading) — explicitly
  deferred in the root ROADMAP §7 until the runtime addon layout and
  discovery rules stabilize.
- Publishing: the versioning scheme for the published api crates and the
  pinning strategy of every consumer.
