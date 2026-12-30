<div align="center">
<img src="https://raw.githubusercontent.com/xtop-cli/web/main/public/img/logo.png" width="200px" alt="Xtop logo" />
</div>
<div align="center">

![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange)
![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)
![Platform](https://img.shields.io/badge/platform-linux%20%7C%20macos%20%7C%20windows-lightgrey)
![ratatui](https://img.shields.io/badge/built%20with-ratatui-red)

*A cross-platform TUI system monitor written in Rust. Uses ratatui for the terminal interface and sinf 0.1.3 for real-time system metrics.*

<p align="center">
  <a href="https://xtop-cli.github.io/web/img/previews/preview1.webp">
    <img src="https://xtop-cli.github.io/web/img/previews/preview1.webp" alt="Main preview" width="900"/>
  </a>
</p>

</div>

<hr>

<h2>Contents</h2>

<ul>
  <li><a href="#features">Features</a></li>
  <li><a href="#previews">Previews</a></li>
  <li><a href="#quick-install">Quick Install</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#documentation">Documentation</a></li>
  <li><a href="#contributing">Contributing</a></li>
  <li><a href="#license">License</a></li>
  <li><a href="#x">X</a></li>
</ul>

<hr>

<h2 id="features">Features</h2>

<ul>
  <li>CPU usage per core with temperature sensing, governor and package power</li>
  <li>RAM and Swap monitoring with historical chart, page cache/buffers and PSI pressure</li>
  <li>Network RX/TX tracking per interface with MAC, IPs and wireless SSID/signal</li>
  <li>Storage and Disk I/O visualization with disk kind, inode usage, partitions and SMART health</li>
  <li>Process list with live search, CPU/Memory/PID/Name sorting and ▲/▼ direction toggling; per-process I/O, priority, security context, cgroups, TCP usage and namespaces in the JSON view</li>
  <li>Battery monitoring (real probes on Linux, macOS and Windows)</li>
  <li>GPU monitoring through <code>sinf</code>, with Linux sysfs and <code>nvidia-smi</code> fallbacks</li>
  <li>Hardware inventory: BIOS/board/chassis, RAM modules, PCI/USB devices, sensors and displays</li>
  <li>Native widget pack: the kernel compiles in the sinf-backed <code>base</code> widget plus the historical <code>header</code>, <code>cpu</code>, <code>memory</code>, <code>storage</code>, <code>network</code>, <code>processes</code>, <code>summary</code>, <code>disk_io</code> and <code>sensors</code> renderers as plain Rust, with no WASM or runtime API dependency; one embedded layout (<code>Base</code>) and the embedded <code>x</code> theme ship alongside it, while extra layouts and themes remain runtime addons</li>
  <li>12 color themes, with <code>x</code> embedded and the other eleven installable from the official catalog</li>
  <li>Layout modes and Detail presets as addons, with the native <code>Base</code> layout embedded and the rest installable from the official catalog</li>
  <li>Full-screen mode for any widget</li>
  <li>Configurable alert thresholds</li>
  <li>Persistent configuration</li>
  <li>Native views: the default pack renders <code>base</code> and the historical widget names (<code>header</code>, <code>cpu</code>, <code>memory</code>, <code>storage</code>, <code>network</code>, <code>processes</code>, <code>summary</code>, <code>disk_io</code>, <code>sensors</code>) directly from sinf data, so historical layouts work without WASM</li>
  <li>Runtime widgets: optional widget addons override the native pack by name and ship sandboxed WASM modules served by the optional runtime provider layer <code>wasm</code> (wasmi fuel and memory limits stay outside the kernel); plugin, effect and extension addons run as helper processes or through the same provider</li>
  <li>Layers: first-class installable capabilities (<code>xtop layer install|list|use|remove|info|run|config</code>) that can add commands (<code>xtop net ...</code>, <code>xtop dev ...</code>), render continuous TUI scenes with responsive layout and a controlled <code>Draw</code> escape, declare actions/shortcuts and config schemas; built-in <code>system</code> keeps the native layout/pack and external layers such as <code>net</code>, <code>dev</code> and the <code>wasm</code> provider install from <code>xtop-layers</code></li>
  <li>Protocol-only APIs: the kernel links <code>xtop-addon-api</code> and <code>xtop-layer-api</code> (<code>0.0.1</code>) as the single source of the shared data model, addon/widget wire formats, layer manifests/scenes and the generic runtime-provider bridge; the four <code>0.1.1</code> author crates remain legacy SDKs</li>
  <li>100-line source rule: every hand-written source, test and script/installer file is at most 100 physical lines, enforced by <code>scripts/structure.sh</code> with an empty allowlist</li>
  <li>Runtime addons: install source or precompiled code under <code>~/.config/xtop/{plugin,effect,widget,layout,theme,extension}</code> with <code>xtop addon install</code> or the typed <code>xtop plugin|effect|widget|extension install</code> groups; typed installs verify the manifest kind before staging. Plugin, effect and extension addons run as processes (<code>process_json_v1</code>) or WASM guests (<code>wasm_v1</code> via the <code>wasm</code> provider layer), and widget addons run as sandboxed WASM modules through the same provider; without it those guests are skipped with a clear <code>xtop layer install wasm</code> hint</li>
  <li>Discoverable addon actions: manifests declare an optional <code>actions</code> list; <code>xtop addon inspect</code>, <code>actions</code> and <code>run</code> expose them, and the clickable TUI command bar runs plugin/extension actions, applies effects live and previews widgets</li>
  <li>Self-update through the detected installation medium: <code>xtop update</code></li>
  <li>Headless CLI monitoring: <code>status</code> (full or per-section, including routes/DNS), <code>processes</code>, <code>watch</code>, <code>hardware</code>, <code>connections</code>, <code>info</code> and <code>doctor</code> with JSON output</li>
  <li>Theme and layout management from the CLI (<code>xtop theme</code>, <code>xtop layout</code>, <code>--change-theme</code>, <code>--gen-config</code>), followed live by running instances</li>
</ul>

<p>See <a href="docs/features.md">docs/features.md</a> for a detailed feature breakdown.</p>

<hr>

<h2 id="previews">Previews</h2>

  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview2.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview2.webp" alt="xtop preview 2" width="100%"/>
    </a>
  </p>

<details>
  <summary><strong>More...</strong></summary>


  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview3.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview3.webp" alt="xtop preview 3" width="100%"/>
    </a>
  </p>

  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview4.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview4.webp" alt="xtop preview 4" width="100%"/>
    </a>
  </p>

  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview5.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview5.webp" alt="xtop preview 5" width="100%"/>
    </a>
  </p>

  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview6.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview6.webp" alt="xtop preview 6" width="100%"/>
    </a>
  </p>

  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview7.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview7.webp" alt="xtop preview 7" width="100%"/>
    </a>
  </p>

  <p align="center">
    <a href="https://xtop-cli.github.io/web/img/previews/preview8.webp">
      <img src="https://xtop-cli.github.io/web/img/previews/preview8.webp" alt="xtop preview 8" width="100%"/>
    </a>
  </p>
</details>

<hr>

<h2 id="quick-install">Quick Install</h2>

<p>Prebuilt binaries are published for Linux (x86_64 glibc/musl and aarch64 glibc), macOS (x86_64 and aarch64) and Windows (x86_64). No Rust toolchain is required. The latest published kernel is <code>xtop-cli</code> <code>0.1.2</code> (branch <code>release/v0.1.2</code>, 2026-12-11); the local source tree now carries <code>0.1.3</code> with the protocol APIs, layers, wasm provider and 100-line gate described here (not published by this workspace).</p>

<h3>Linux / macOS (prebuilt)</h3>

<pre><code>curl -fsSL https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.sh | bash</code></pre>

<h3>Windows (prebuilt, PowerShell)</h3>

<pre><code>irm https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.ps1 | iex</code></pre>

<p>Pin a published version with <code>--version 0.1.2</code> (or <code>-Version 0.1.2</code> on Windows). The installers verify the release <code>SHA256SUMS</code> and, when cosign is available, the keyless signature. See <a href="docs/installation.md">docs/installation.md</a> for prefixes and verification flags.</p>

<h3>From source</h3>

<h4>Linux</h4>

<pre><code>curl -fsSL https://raw.githubusercontent.com/xtop-cli/xtop/main/install.sh | bash</code></pre>

<h4>Windows (requires Rust)</h4>

<pre><code>irm https://raw.githubusercontent.com/xtop-cli/xtop/main/install.ps1 | iex</code></pre>

<p>macOS from source: <code>cargo install xtop-cli</code> (or <code>cargo install --git https://github.com/xtop-cli/xtop</code>) includes the native widget pack (<code>base</code> plus the historical widget renderers), the native <code>system</code> layer and the runtime process-addon host. WASM guests need the optional provider layer installed with <code>xtop layer install wasm</code>; without it those guests are skipped with a clear install hint and the native pack keeps working. Plugins, effects, widgets and extensions are installed as runtime addons with the typed <code>xtop plugin|effect|widget|extension</code> groups, and layers with <code>xtop layer install</code>.</p>

<p>The kernel links the two protocol-only API crates
<code>xtop-addon-api</code> and <code>xtop-layer-api</code> (<code>0.0.1</code>)
as the single source of the shared data model, addon/widget wire formats,
layer manifests/scenes and the generic runtime-provider bridge. It does not
link <code>wasmi</code>: the optional <code>wasm</code> layer owns the WASM
engine. The four older <code>0.1.1</code> author crates
(<code>xtop-plugin-api</code>, <code>xtop-widget-api</code>,
<code>xtop-effect-api</code>, <code>xtop-extension-api</code>) remain legacy
SDKs and are not kernel dependencies. <code>default = []</code>, and the
manifest has no implementation crate, <code>[patch]</code> section or git
dependency.</p>

<h3>Build from Source</h3>

<pre><code>git clone https://github.com/xtop-cli/xtop.git
cd xtop
cargo run --release</code></pre>

<p>For detailed installation instructions, see <a href="docs/installation.md">docs/installation.md</a>.</p>

<hr>

<h2 id="quick-start">Quick Start</h2>

<p>Run <code>xtop</code> after installation. Key controls:</p>

<table>
  <thead>
    <tr><th>Key</th><th>Action</th></tr>
  </thead>
  <tbody>
    <tr><td><kbd>q</kbd></td><td>Quit (saves config)</td></tr>
    <tr><td><kbd>?</kbd></td><td>Toggle help overlay</td></tr>
    <tr><td><kbd>t</kbd> / <kbd>T</kbd></td><td>Next / previous theme</td></tr>
    <tr><td><kbd>l</kbd></td><td>Next layout mode</td></tr>
    <tr><td><kbd>f</kbd> / <kbd>F</kbd></td><td>Toggle / cycle full-screen</td></tr>
    <tr><td><kbd>/</kbd> / <kbd>ctrl+p</kbd></td><td>Open the command bar</td></tr>
    <tr><td>Click</td><td>Open the command bar; click rows to run/select</td></tr>
    <tr><td><kbd>ctrl+f</kbd></td><td>Filter processes</td></tr>
  </tbody>
</table>

<p>For full usage details, see <a href="docs/usage.md">docs/usage.md</a>.</p>

<hr>

<h2 id="documentation">Documentation</h2>

<ul>
  <li><a href="docs/architecture.md">Architecture</a> -- layers, module structure and the 100-line file rule</li>
  <li><a href="docs/features.md">Features</a> -- detailed feature breakdown</li>
  <li><a href="docs/installation.md">Installation</a> -- full install and uninstall guide</li>
  <li><a href="docs/usage.md">Usage</a> -- keybindings, modules, help overlay</li>
  <li><a href="docs/commands.md">Commands</a> -- complete CLI reference and per-command help</li>
  <li><a href="docs/core.md">Kernel core</a> -- reusable core architecture and responsibilities</li>
  <li><a href="docs/configuration.md">Configuration</a> -- config file and settings reference</li>
  <li><a href="docs/customization.md">Customization</a> -- custom themes and layouts</li>
  <li><a href="docs/colors.md">Colors</a> -- palette reference for the 12 shipped themes</li>
  <li><a href="docs/benchmarks.md">Benchmarks</a> -- xtop vs resource monitors (startup, CPU, RSS, footprint)</li>
  <li><a href="docs/plugin.md">Plugins</a> -- plugin architecture and authoring</li>
  <li><a href="docs/multi-repo.md">Multi-repo architecture</a> -- ecosystem RFC and layout</li>
  <li><a href="ROADMAP.md">Roadmap</a></li>
  <li><a href="CHANGELOG.md">Changelog</a></li>
  <li><a id="contributing" href="CONTRIBUTING.md">Contributing</a></li>
  <li><a id="license" href="LICENSE">License</a></li>
</ul>

<hr>

<h2 id="license">License</h2>

<p>GPL-3.0-or-later. See <a href="LICENSE">LICENSE</a>.</p>

<div id="x" align="center">
<h2>X</h2>

<a href="https://www.xscriptor.io">Dev</a>
 & 
<a href="https://github.com/xscriptor">Github Profile</a>
 & 
<a href="https://www.xscriptor.com">Xscriptor</a>