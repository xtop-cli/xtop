# Multi-repo architecture (xtop-cli org)

> Status: **live** (updated 2026-12-30). Architecture RFC, repository split,
> dependency direction and integration modes. Per-area docs live in each
> repo's `docs/` folder.

## Organizations and repositories

| Org / repo | Role | Content |
|---|---|---|
| `xtop-cli/xtop` | **Kernel** | one library + one binary: `core` (providers, state, theme, layout, pack render interface, plugins runtime, addons, layers, config, assets), `cli` (dispatch and commands), `tui` (packs, layers scene renderer, input, overlays, terminal backends). Links `xtop-addon-api` and `xtop-layer-api`; no `wasmi`. |
| `xtop-cli/api` | **Protocol APIs** | new protocol-only crates `xtop-addon-api` (shared serde model, addon manifest/kinds/protocols, process requests, effect frames, widget wire) and `xtop-layer-api` (layer manifest/scene/Draw, actions/config/state, request/response, provider bridge) at `0.0.1`; legacy author SDKs `xtop-plugin-api`, `xtop-widget-api`, `xtop-effect-api`, `xtop-extension-api` frozen at `0.1.1` |
| `xtop-cli/xtop-layers` | **Layer ecosystem** | central `catalog` + one repo per layer: `dev`, `net`, `wasm` provider, plus future layers. Local workspace at `../xtop-layers/<name>/`; each subfolder is uploaded as its own repo, not a monorepo. |
| `xtop-cli/web` | **Site/docs** | Next.js site and documentation mirror |
| `xtop-cli/widgets` | Renderers | legacy compile-time reference packs against `xtop-widget-api` (not linked by the kernel) |
| `xtop-cli/layouts` | Layouts | JSONC layout assets; kernel owns the layout model/loader and embeds `Base` |
| `xtop-cli/themes` | Themes + asset catalog | 12 JSONC themes and `catalog.json` (fetch URL for downloadable themes/layouts); Xscriptor themes GPL-3.0-or-later, other authors keep their licenses |
| `xtop-cli/plugins` | Author sources | legacy samurai/ external hosts, wasm guest SDK (`xtop-wasm-guest`), `xtop-wasm-contract`; `xtop-wasm-host` source is absorbed by the `wasm` provider layer |
| `xtop-cli/extensions` | Kernel hooks | legacy MCP server against legacy `xtop-extension-api`; runtime extension addons use the addon protocol |
| `xtop-cli/effects` | Animation | legacy fade reference; runtime effect addons use the addon protocol |

Local layout:

```
xtop-cli/
  api/  xtop/  xtop-layers/{catalog,dev,net,wasm}/  web/  context/
  widgets/  layouts/  themes/  plugins/  extensions/  effects/
```

## Dependency direction

```
xtop-addon-api <-------- xtop-layer-api
      ^                        ^
      |                        |
      +---------- xtop --------+
             (links both always)

xtop-layers/{net,dev,wasm} -> xtop-addon-api, xtop-layer-api (layer protocol)
```

- The kernel links the two protocol-only APIs (`0.0.1`) as the single source
  of the shared data model and wire formats. Internal kernel interfaces are
  `core/plugins/runtime` (plugin host traits) and `core/pack` (native pack
  render interface); there are no internal copies of the public protocols.
- `xtop-layer-api` depends on `xtop-addon-api` for the model. The layer API
  owns manifests/scenes/config/state/actions/requests/responses and the
  generic runtime-provider bridge (`provides`, `guest_runtime`, provider
  operations).
- The four older author crates remain at `0.1.1` as legacy SDKs, not linked
  by the kernel and not extended with new versions.
- `xtop` never links `wasmi`/`wasmtime`. The `wasm` provider layer is a
  native layer (`provides: ["wasm"]`) that owns the engine and serves guest
  modules for widgets, layers, plugins, effects and extensions. A generic
  provider bridge in the kernel talks JSON lines to installed providers; if
  no provider is installed, guests fail or are skipped with
  `xtop layer install wasm`.
- Layers install from the `xtop-layers` catalog, a local path, a git URL or a
  prebuilt binary (`--binary`, `--manifest`, `--sha256`); the CLI never
  recompiles xtop. The built-in `system` layer uses the native pack and JSONC
  layouts.

## Integration modes

| Mode | Mechanism | Current use |
|---|---|---|
| Runtime addons | `<config>/{plugin,effect,widget,layout,theme,extension}/<id>/`; `process_json_v1` processes or `wasm_v1` guests via provider | plugins, effects, widgets, extensions, themes/layouts |
| Layers | `<config>/layers/<name>/`; `xtop layer ...` + `xtop <layer> ...`; native persistent process or wasm guest via provider; scene + `Draw` | built-in `system`; installable `net`, `dev`, `wasm` provider, future layers |
| Legacy author SDKs | compile-time crates against `0.1.1` APIs | external authors only; not linked by kernel |

Base build (`default = []`) is native: native pack, embedded `Base` layout,
`x` theme, built-in system layer, process addon host and provider bridge.
No WASM engine is embedded.

## Licensing

Official repositories under `xtop-cli` and `xtop-layers` are
GPL-3.0-or-later; Xscriptor-authored material is GPL and user contributions
remain under the license chosen by their authors (see each repository's
`LICENSE` note). Third-party addons and layers created outside these
repositories are independent works that communicate through the documented
JSON protocols (and as separate processes for native code). Their authors
choose their own license and are not bound by xtop's GPL. This applies to
addons (plugins, widgets, effects, extensions, themes, layouts) and layers
equally.

## Publication state

Published: `xtop-cli 0.1.2` (crates.io), legacy author crates `0.1.1`,
and the protocol APIs `xtop-addon-api 0.0.1` + `xtop-layer-api 0.0.1`
(crates.io, 2026-12-30, in that order). Local source is `xtop-cli 0.1.3`
(consuming `xtop-addon-api`/`xtop-layer-api` `0.0.1` from crates.io) with
layer repos `0.0.1` (source-only, no prebuilt binaries yet); `xtop-cli 0.1.3`
and layer repos `0.0.1` are not published yet.
