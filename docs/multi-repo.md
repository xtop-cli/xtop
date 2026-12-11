# Multi-repo architecture (xtop-cli org)

> Status: **live** (updated 2026-12-11). This document is the ecosystem
> architecture RFC location: it describes how the xtop-cli organization is
> split into repos, how the pieces depend on each other, and where the design
> is headed. Detailed per-area docs live in each repo's `docs/` folder; the
> push order and milestone state live in the root `ROADMAP.md` of the
> workspace.

## Organization

| Repo (xtop-cli) | Role | Content |
|---|---|---|
| `api` | **Contracts** | workspace with the four author-facing contract crates: `xtop-plugin-api` (data model, plugin/host traits, `AlertThresholds`, `PluginWidget`), `xtop-widget-api` (pack registration + glyph helpers), `xtop-effect-api` (frame effects) and `xtop-extension-api` (extension protocol). All are published at `0.1.1`; the runtime addon protocol no longer lives here |
| `xtop` | **Kernel** | the app: one library plus one binary, `src/` split into `core` (config, providers, state, theme, plugins, internal layout and the external `xtop-wasm-host` client), `cli` (dispatch and commands) and `tui` (rendering, input, platform terminal backends). Self-contained: no `xtop-*` crate dependencies and no `wasmi` |
| `widgets` | **Renderers** | addon packs of widget renderers against `xtop-widget-api` (the kernel's `base` widget is native; packs such as the per-widget crates and `custom/` community are installed addons) |
| `layouts` | **Arrangement** | layout JSONC assets: `layouts/default/` (10 JSONC files, catalog addons) and `layouts/custom/` (community catalog assets); the model, JSONC loader and layout modes now live in the kernel's `core/layout`, which embeds only its native `Base` layout |
| `plugins` | **Functionality** | plugin implementations against `xtop-plugin-api` (`xtop-plugin-samurai`), the external `xtop-wasm-host` helper (`xtop-plugin-wasm`), the guest SDK (`xtop-wasm-guest`) and the shared `xtop-wasm-contract`/`xtop-widget-replay` crates; `xtop-plugin-external` remains an alternative helper-process host. The kernel keeps a local client and replay copy |
| `extensions` | **Kernel hooks** | extensions against `xtop-extension-api`; process actions run; server-style hosting is pending |
| `effects` | **Animation** | frame effects against `xtop-effect-api` (`xtop-effect-fade`); the kernel now selects runtime effect addons only |

Local development layout (sibling checkouts in one folder, as in this
workspace):

```
/home/x/xtop-cli/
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
   │           │ │           │ │ extensions │ │ (samurai)    │
   └───────────┘ └───────────┘ └────────────┘ └──────────────┘

   ┌──────────────────────────────────────────────┐
   │ xtop kernel: internal copies + external host │
   └──────────────────────────────────────────────┘
```

- **`api`**: pure types + protocols (manifests, capabilities, errors,
  snapshot model, provider/widget/extension/effect contracts). Depends only
  on `ratatui`/`serde`. The four crates are published at `0.1.1` as the
  contracts for external authors.
- **`xtop` kernel**: hosts the ecosystem — implements the internal
  `HostState` / `WidgetState` copies for its live state, runs
  `PluginManager` and the composite provider, renders layouts by resolving
  widget names, drives the external `xtop-wasm-host` helper and runtime
  effect addons. It links no `xtop-*` crate and no implementation crate.
- **`widgets` / `layouts` / `plugins` / `extensions` / `effects`**: consume
  the `api` types; each repo compiles standalone and never depends on the
  kernel.

## Integration modes

| Level | Mechanism | Use |
|---|---|---|
| Dev-time | `xtop plugin install <name>` (clones, self-edits the kernel `Cargo.toml`, runs `cargo check`) | First steps with a plugin repo |
| Runtime addons (today) | `process_json_v1` plugin/effect addons in `plugin/<id>/` and `effect/<id>/`; external `xtop-wasm-host` helper for `wasm_v1` widget addons in `widget/<id>/` (legacy bare `wasm/`) | Third-party code without recompiling the kernel — see `customization.md` ("Runtime Widgets") |
| Runtime (future, RFC) | extension hosting and binary/ABI discovery of `xtop-plugin-*` / `xtop-effect-*` / `xtop-extension-*` in config dirs + `XTOP_*_DEV_DIR` | Third parties without recompiling — see the root ROADMAP §7 deferred list |

The kernel never requires any external repo at runtime. It links no
`xtop-*` crate and no implementation crate; the data model, render contract
and addon JSON protocol are kernel-local copies. A clean build has no git
dependencies or local patches; the internal layout loader and the external
`xtop-wasm-host` helper replace the former `xtop-layout`, `xtop-plugin-wasm`
and `xtop-widget-replay` dependencies. Widget pack crates are addons and
never part of the base build.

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

- a contributor can ship a widget pack, layout, plugin, extension or effect
  without touching the kernel code base;
- every sibling repo compiles against the api contracts alone (testable in
  isolation, no kernel import);
- the kernel stays a thin host: its internal copies define the host side,
  while widget renderers, layouts and addons come from the ecosystem.

Single-source rules that keep the split honest (see the root ROADMAP
"decisions" section):

- the author-facing metrics model and plugin protocol live in
  `xtop-plugin-api`; the kernel keeps an internal copy of the same shapes;
- widget registration and glyph/style mapping live in `xtop-widget-api`
  (the plugin-side widget is `xtop_plugin_api::PluginWidget`); the kernel
  keeps an internal render-contract copy;
- ecosystem constants live at the producer (`xtop-plugin-samurai` exports
  `PLUGIN_ID` and its 12 action names).

## Phases

1. **F0 (done)**: org `xtop-cli`, repos created, local clones in one folder.
2. **F1 (done)**: `api` contract crates extracted from the kernel's domain
   model; kernel + siblings consume them.
3. **F2 (done)**: samurai moved to the `plugins` repo; server-style
extensions moved to `extensions`.
4. **F3 (done)**: `effects` workspace with the fade effect.
5. **F4 (done)**: extension host contract + process-action extension
   addons.
6. **F5 (done)**: the kernel vendors the layout loader and internalizes the
   data model, render contract and addon protocol; the WASM sandbox moved to
   the external `xtop-wasm-host` helper. All compile-time ecosystem
   dependencies, features and patches are removed, and the kernel links no
   `xtop-*` crate.
7. **F6 (partial)**: the four api crates are published at `0.1.1`; per-repo
   CI and kernel releases remain pending (see the root ROADMAP §6/§7).

## Open RFC topics

- Runtime dynamic discovery (ABI or directory-based loading) — explicitly
  deferred in the root ROADMAP §7 until the compile-time feature model stops
  being coherent.
- Publishing: the versioning scheme for the published api crates and the
  pinning strategy of every consumer.
