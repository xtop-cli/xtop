<h1>Features</h1>

<p>Detailed breakdown of xtop's monitoring and interface capabilities.</p>

<hr>

<h2 id="headless-cli">Headless CLI</h2>

<ul>
  <li><code>xtop status</code> prints a one-shot system snapshot, including disk I/O; <code>--json</code> emits a stable schema.</li>
  <li><code>xtop status &lt;section&gt;</code> gives a quick focused answer: <code>cpu</code>, <code>memory</code>/<code>ram</code>, <code>swap</code>, <code>load</code>, <code>uptime</code>, <code>disks</code>, <code>disk-io</code>, <code>network</code>, <code>battery</code> or <code>gpu</code>.</li>
  <li><code>xtop processes</code> prints a sortable, filterable process list with optional JSON output.</li>
  <li><code>xtop watch</code> repeats the snapshot at a configurable interval and can emit JSON Lines.</li>
  <li><code>xtop info</code> and <code>xtop doctor</code> report build features, paths, assets and local prerequisites without starting the TUI.</li>
  <li><code>xtop completions</code> prints bash, zsh, fish or PowerShell completions.</li>
</ul>

<hr>

<h2 id="system-monitoring">System Monitoring</h2>

<h3 id="cpu">CPU</h3>

<ul>
  <li>Usage percentage per core and per thread, displayed as horizontal gauges.</li>
  <li>Maximum CPU temperature reading when hardware sensors are available.</li>
  <li>Color-coded bars that visually indicate load levels.</li>
</ul>

<h3 id="memory">Memory</h3>

<ul>
  <li>RAM usage gauge showing used, total, and percentage.</li>
  <li>Swap usage gauge.</li>
  <li>Historical line chart tracking RAM usage over time.</li>
  <li>Configurable number of history data points.</li>
</ul>

<h3 id="network">Network</h3>

<ul>
  <li>Real-time upload (TX) and download (RX) tracking per network interface.</li>
  <li>Total data transferred displayed alongside current transfer speeds.</li>
</ul>

<h3 id="storage">Storage</h3>

<ul>
  <li>Disk usage gauges per mount point showing used, available, and total space.</li>
  <li>Visual percentage bars for each mounted filesystem.</li>
</ul>

<h3 id="disk-io">Disk I/O</h3>

<ul>
  <li>Read and write speed tracking per disk device.</li>
  <li>Displayed in bytes per second with automatic unit scaling.</li>
</ul>

<h3 id="processes">Processes</h3>

<ul>
  <li>Scrolling list of running processes sorted by CPU usage.</li>
  <li>Live search filtering by process name.</li>
  <li>Command bar (<code>/</code> or <code>ctrl+p</code>) with Themes, Layouts, Plugins and Processes pages; plugins can be enabled/disabled and the choice is persisted.</li>
  <li>Displays process name, CPU usage, and memory usage.</li>
  <li>Unavailable process fields render as <code>?</code> in the TUI (user, command line and executable path when the OS does not expose them, e.g. protected Windows processes or other users' processes without privileges); the headless table shows <code>-</code> for a missing user, and the Windows process state stays empty because sinf does not expose it.</li>
</ul>

<h3 id="gpu">GPU</h3>

<ul>
  <li>GPU usage gauges: real data on Linux (NVIDIA via <code>nvidia-smi</code>, AMD/Intel via <code>/sys/class/drm</code>); NVIDIA is also detected via <code>nvidia-smi</code> on macOS and Windows. AMD/Intel GPUs and Apple GPUs expose no public utilization API, so the widget stays empty for them (no fabricated readings).</li>
</ul>

<h3 id="battery">Battery</h3>

<ul>
  <li>Battery charge level gauges: real data on Linux (<code>/sys/class/power_supply</code>), macOS (<code>pmset</code>) and Windows (<code>GetSystemPowerStatus</code>, aggregate battery). Machines without a battery show the honest empty state.</li>
</ul>

<hr>

<h2 id="theming">Theming</h2>

<ul>
  <li>12 color schemes: the base <code>x</code> theme is embedded; the other JSONC theme files are catalog assets installed with <code>xtop theme download &lt;name&gt;</code>.</li>
  <li>Custom themes defined as JSONC files with an explicit background/foreground pair and a 16-entry hex color palette (legacy 16-slot-only files still load).</li>
  <li>Always-legible themes: every theme is contrast-normalized at load (WCAG floors for text and mark roles, UX8.2); shipped files stay canonical.</li>
  <li>Instant theme cycling with <kbd>t</kbd> (next) and <kbd>T</kbd> (previous).</li>
  <li>Palette reference in <a href="colors.md">colors.md</a>.</li>
</ul>

<hr>

<h2 id="layouts">Layouts</h2>

<ul>
  <li>Layout modes and presets: the native <code>Base</code> layout is embedded; the mode layouts (including <code>Dashboard</code>) and the <code>Detail Dashboard</code>, <code>Detail Network</code> and <code>Detail Processes</code> presets are catalog assets installed with <code>xtop layout download &lt;name&gt;</code>.</li>
  <li>Native widget pack: <code>base</code> plus the historical <code>header</code>, <code>cpu</code>, <code>memory</code>, <code>storage</code>, <code>network</code>, <code>processes</code>, <code>summary</code>, <code>disk_io</code> and <code>sensors</code> renderers are compiled into the kernel as plain Rust, so catalog and user layouts using those names render without WASM.</li>
  <li>Custom layouts defined as JSONC files with a recursive split/widget tree; every widget instance can carry an <code>options</code> object (CPU basis, cores, ifaces, ...) driven by the layout file.</li>
  <li>Full-screen mode for any widget toggled with <kbd>f</kbd>.</li>
  <li>Responsive design that adapts to terminal width and height automatically.</li>
  <li>Minimal fallback layout for very small terminals.</li>
</ul>

<hr>

<h2 id="alert-thresholds">Alert Thresholds</h2>

<ul>
  <li>Visual warnings when CPU, memory, or disk usage exceeds configurable limits.</li>
  <li>Color changes to red and warning indicators in widget titles.</li>
</ul>

<hr>

<h2 id="persistence">Persistence</h2>

<ul>
  <li>Current theme, layout, update interval, history points, alert thresholds and glyph style are saved automatically on quit.</li>
  <li>Configuration is stored as <code>config.json</code> in the platform config dir: <code>~/.config/xtop/</code> on Linux, <code>~/Library/Application Support/xtop/</code> on macOS, <code>%APPDATA%\xtop</code> on Windows.</li>
</ul>

<hr>

<h2 id="extensibility">Extensibility</h2>

<ul>
  <li>Plugins, runtime widgets, extensions and effects are addons installed with the typed <code>xtop plugin|widget|extension|effect install</code> groups; the base build links none of their implementation crates.</li>
  <li>Runtime widgets are optional overrides, not required for historical layouts: the optional <code>wasm</code> provider layer runs <code>wasm_v1</code> widget addons and <code>runtime: wasm</code> guests as sandboxed <code>.wasm</code> modules (wasmi, fuel and memory limits), while plugin and effect addons run as line-delimited JSON helper processes. The kernel does not link wasmi; without the provider layer those guests are skipped with an <code>xtop layer install wasm</code> hint. Runtime widgets register through the plugin path, keep precedence over the compiled-in native pack, and are referenced in layouts by name — see <a href="customization.md#runtime-widgets">customization.md</a>.</li>
  <li>Layers are installable capabilities separate from addons: <code>xtop layer install|list|use|remove|info|run|config</code> and direct <code>xtop &lt;layer&gt; ...</code> commands; the built-in <code>system</code> layer keeps the native pack and JSONC layouts, and external layers such as <code>net</code> and <code>dev</code> render continuous, responsive scenes (<code>Split</code>, <code>Panel</code>, <code>Text</code>, <code>Gauge</code>, <code>Bar</code>, <code>Sparkline</code>, <code>Chart</code>, <code>Table</code>, <code>ProcessTable</code>, <code>Widget</code> plus a controlled <code>Draw</code> escape) with actions, config schemas and English <code>--help</code> at every level.</li>
  <li>External themers can switch the active theme with <code>xtop --change-theme &lt;theme&gt;</code>; running instances follow the persisted change within one tick.</li>
</ul>

<hr>

<p align="center">
  <a href="../README.md">Back to README</a>
</p>
