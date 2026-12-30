<h1 id="customization-guide">Customization Guide</h1>

<p>xtop supports runtime customization of color themes and layout modes via external JSONC files. This guide explains how to create and manage your own themes and layouts.</p>

<hr>

<h2 id="table-of-contents">Table of Contents</h2>

<ul>
  <li><a href="#themes">Themes</a>
    <ul>
      <li><a href="#theme-location">Location</a></li>
      <li><a href="#theme-format">Format</a></li>
      <li><a href="#palette-reference">Palette Reference</a></li>
      <li><a href="#starter-themes">Starter Themes</a></li>
      <li><a href="#loading-order">Loading Order</a></li>
      <li><a href="#theme-tips">Tips</a></li>
    </ul>
  </li>
  <li><a href="#layouts">Layouts</a>
    <ul>
      <li><a href="#layout-location">Location</a></li>
      <li><a href="#layout-format">Format</a></li>
      <li><a href="#size-constraints">Size Constraints</a></li>
      <li><a href="#available-widgets">Available Widgets</a></li>
      <li><a href="#layout-examples">Examples</a></li>
      <li><a href="#starter-layouts">Starter Layouts</a></li>
      <li><a href="#cycling-order">Cycling Order</a></li>
      <li><a href="#layout-notes">Notes</a></li>
    </ul>
  </li>
  <li><a href="#widget-packs">Widget Addons</a></li>
  <li><a href="#runtime-widgets">Runtime Widgets (WASM / Process Addons)</a></li>
</ul>

<hr>

<h2 id="themes">Themes</h2>

<h3 id="theme-location">Location</h3>

<p>Theme files live in the <code>themes/</code> subfolder of the platform config
directory (the same tree as <code>config.json</code> and the layouts):</p>

<pre><code>~/.config/xtop/themes/*.jsonc                (Linux)
~/Library/Application Support/xtop/themes/   (macOS)
%APPDATA%\xtop\themes\                       (Windows)
</code></pre>

<p>The directory and the base <code>x.jsonc</code> file are created
automatically on first run. Install the other themes with
<code>xtop theme download &lt;name&gt;</code>.</p>

<h3 id="theme-format">Format</h3>

<p>Each theme file defines a <code>name</code>, an explicit
<code>background</code>/<code>foreground</code> pair and a 16-entry
<code>palette</code> (format v2, UX8.1). Colors are hex strings with an
optional <code>#</code> prefix. Comments (<code>//</code> and <code>/* */</code>)
are supported in JSONC files. The <code>background</code>/<code>foreground</code>
keys are optional for third-party files written against the old 16-slot
format: absent keys fall back to <code>palette[0]</code> /
<code>palette[7]</code>. The palette entries are not arbitrary colors: every
slot has a fixed <strong>role</strong> (see the
<a href="#palette-reference">Palette Reference</a>), so themes stay
interchangeable and every renderer — widget packs and kernel chrome alike —
picks colors by role, never by taste.</p>

<pre><code>{
    // my-custom-theme -- Dark background, warm accents
    "name": "my-custom-theme",
    "background": "#1a1b1c", // screen/frame background (role bg)
    "foreground": "#abb2bf", // primary text (role fg)
    "palette": [
        "#1a1b1c", //  0: legacy background alias (ROLE_BG)
        "#e06c75", //  1: alert red (high fills, avg cpu line)
        "#98c379", //  2: good green (normal fills, RAM line)
        "#e5c07b", //  3: warn yellow (gradient mid stop)
        "#d19a66", //  4: read / RX (network RX, disk reads)
        "#c678dd", //  5: write / TX / GPU (network TX, disk writes)
        "#56b6c2", //  6: accent (titles, headers, selection)
        "#abb2bf", //  7: legacy foreground alias (ROLE_FG)
        "#3e4451", //  8: dim (zebra rows, separators, dividers)
        "#e06c75", //  9..15: bright series ramp (multi-series charts)
        "#98c379",
        "#e5c07b",
        "#d19a66",
        "#c678dd",
        "#56b6c2",
        "#abb2bf"
    ]
}</code></pre>

<h3 id="contrast-normalization">Contrast normalization (UX8.2)</h3>

<p>Every theme is normalized once, right after parsing, against its explicit
<code>background</code>. The engine measures the WCAG contrast ratio of each
role and auto-lifts the colors that fail their floor, deterministically and
hue-preserving (colors move toward white on dark backgrounds, toward black
on light ones, in small steps until the floor clears):</p>

<table>
  <thead>
    <tr><th>Role</th><th>Floor</th><th>Source</th></tr>
  </thead>
  <tbody>
    <tr><td>foreground text</td><td>4.5:1</td><td>explicit <code>foreground</code> (legacy files: slot 7)</td></tr>
    <tr><td>accent</td><td>3.0:1</td><td>slot 6</td></tr>
    <tr><td>dim</td><td>3.0:1</td><td>slot 8</td></tr>
    <tr><td>zebra-row text</td><td>3.0:1</td><td>foreground painted over the dim stripe (slots share 8)</td></tr>
    <tr><td>series ramp / accents</td><td>2.0:1</td><td>slots 1–5, 7, 9–15 (colored marks on the background)</td></tr>
  </tbody>
</table>

<p>The dim floor and the zebra-row-text floor share slot 8, so they cannot
both hold on palettes whose foreground sits close to the background:
zebra-row text always wins, and dim keeps the highest value that still
clears it (for the shipped <code>helsinki</code>/<code>oslo</code> palettes
no lift is possible at all and dim keeps its canonical value). The lifted
values replace the in-memory palette entries, so renderers keep reading
<code>theme_palette()</code> and the role accessors unchanged — the
<strong>shipped/user files are never rewritten</strong>: normalization
happens at load only.</p>

<h3 id="palette-reference">Palette Reference</h3>

<p>This table is the single truthful role reference: the kernel theme
accessors (<code>bg()</code>/<code>fg()</code>/<code>accent()</code>/<code>dim()</code> in
<code>src/core/theme/model.rs</code>) and the widget packs' <code>ROLE_*</code> constants
(widgets repo, <code>src/util.rs</code>) map to exactly these slots, and the usage
column reflects what the code really paints today. If a renderer needs a
color, it takes it from here — no undocumented palette index. Text is drawn
with the explicit <code>foreground</code>/<code>background</code> pair
(<code>theme_fg()</code>/<code>theme_bg()</code> on the widget contract);
the palette slots feed the colored marks.</p>

<table>
  <thead>
    <tr>
      <th>Index</th>
      <th>Role</th>
      <th>Actual usage (kernel + widget packs)</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>0</code></td>
      <td>legacy background alias (<code>ROLE_BG</code>)</td>
      <td>Terminal/block background of the packs' frames; the screen itself paints the explicit <code>background</code> key (<code>Theme::bg()</code>)</td>
    </tr>
    <tr>
      <td><code>1</code></td>
      <td>alert (<code>ROLE_ALERT</code>)</td>
      <td>Red/high fills: CPU/mem/swap gauges past their alert threshold, the CPU average chart line, the minimal-view CPU gauge</td>
    </tr>
    <tr>
      <td><code>2</code></td>
      <td>good (<code>ROLE_GOOD</code>)</td>
      <td>Green/normal fills: low gradient stop, RAM history line, battery fill, minimal-view memory gauge</td>
    </tr>
    <tr>
      <td><code>3</code></td>
      <td>warn (<code>ROLE_WARN</code>)</td>
      <td>Yellow fills: gradient mid stop for CPU/mem/storage/swap at or above 50% but below the alert threshold</td>
    </tr>
    <tr>
      <td><code>4</code></td>
      <td>read/RX (<code>ROLE_RX</code>)</td>
      <td>Download/read metrics: network RX totals/lines, disk_io read gauges</td>
    </tr>
    <tr>
      <td><code>5</code></td>
      <td>write/TX (<code>ROLE_TX</code>)</td>
      <td>Upload/write metrics: network TX totals/lines, disk_io write gauges, GPU fill</td>
    </tr>
    <tr>
      <td><code>6</code></td>
      <td>accent (<code>ROLE_ACCENT</code>)</td>
      <td>Accents: process table header/selection, help key spans, overlay titles/borders; <code>Theme::accent()</code></td>
    </tr>
    <tr>
      <td><code>7</code></td>
      <td>legacy foreground alias (<code>ROLE_FG</code>)</td>
      <td>Near-white anchor of the base hue family; can legitimately equal the background (Paris slot 7 == its background — renderers draw text with the explicit <code>foreground</code>, <code>Theme::fg()</code>)</td>
    </tr>
    <tr>
      <td><code>8</code></td>
      <td>dim (<code>ROLE_DIM</code>)</td>
      <td>Dim/secondary: zebra row backgrounds, column separators, chart dividers, muted notes; <code>Theme::dim()</code></td>
    </tr>
    <tr>
      <td><code>9</code>–<code>15</code></td>
      <td>bright series ramp (<code>ROLE_SERIES_START</code>..<code>ROLE_SERIES_END</code>)</td>
      <td>Seven bright variants for multi-series charts (per-core history lines, cycle by series index)</td>
    </tr>
  </tbody>
</table>

<p>The shipped themes repeat the base hue family in slots 9–15 (bright
variants of slots 1–7 in the same order), which is what makes the series
ramp look coherent. Keep that convention when writing a theme: slots 9–15
should stay distinguishable from each other and from slots 1–8.</p>

<h3 id="starter-themes">Starter Themes</h3>

<p>xtop defines <strong>12 themes</strong>. The <code>x</code> palette (almost-black
background, purple-pink accents) is embedded in the binary as the startup
fallback and base theme. The other themes are catalog assets: install them
with <code>xtop theme download &lt;name&gt;</code> (or all at once with
<code>xtop theme download --all</code>). Download metadata (version, author,
license and checksum) is recorded in <code>assets.json</code> next to
<code>config.json</code>.</p>

<p>To restore the base theme file explicitly, run <code>xtop --gen-config</code>.
The JSONC sources for downloadable themes live in the
<code>xtop-cli/themes</code> repository under <code>themes/</code>; only the
embedded base seed <code>x</code> stays in this repository at
<code>assets/themes/x.jsonc</code>.</p>

<p><strong>Available themes:</strong> <code>x</code>, <code>berlin</code>, <code>bogota</code>,
<code>helsinki</code>, <code>lahabana</code>, <code>london</code>, <code>madrid</code>,
<code>miami</code>, <code>oslo</code>, <code>paris</code>, <code>praha</code>,
<code>tokio</code>.</p>

<p>All theme palettes are documented in <a href="colors.md"><code>colors.md</code></a>.</p>

<h3 id="switching-themes-from-the-cli">Switching Themes from the CLI</h3>

<p><code>xtop --change-theme &lt;name&gt;</code> (or <code>xtop theme set
&lt;name&gt;</code>) changes the active theme and persists it to
<code>config.json</code>, so the next start uses it. A running instance
follows the change live within one tick because the TUI run loop polls the
persisted selection — no restart and no IPC needed. This is the hook for
external themers: e.g. a Hyprland theme switcher script can run
<code>xtop --change-theme tokio</code> alongside its own theme changes. Unknown
names fail with the list of installed themes and a download hint.</p>

<h3 id="loading-order">Loading Order</h3>

<ol>
  <li>The compiled-in <code>x</code> palette (startup fallback, index 0).</li>
  <li>Themes from the themes directory (base, downloaded and user files) load on top;
      a file reusing the name <code>x</code> overrides the compiled palette in
      place.</li>
  <li>If a custom theme has the same name as a shipped one, it <strong>replaces</strong>
      it; new names are appended after the shipped set.</li>
</ol>

<h3 id="theme-tips">Tips</h3>

<ul>
  <li>Try the grayscale themes (<code>london</code>, <code>berlin</code>) as a base and add your own accent colors.</li>
  <li>Prefer writing the explicit <code>background</code>/<code>foreground</code> keys: the fallback (slot 0/slot 7) is only for legacy files, and a slot-7 foreground can equal the background (the shipped Paris palette keeps that quirk on purpose — the explicit pair is what the roles are anchored on).</li>
  <li>Do not fight the contrast normalizer: roles below their floor are lifted at load. Write the palette you want; the engine guarantees the floors in-memory while the file stays canonical.</li>
  <li>Slots 9–15 are the bright series ramp: make each entry a brighter sibling of slots 1–7 in order so multi-series charts stay distinct.</li>
  <li>Never repurpose a slot: renderers pick colors by the role table above, so a theme that reorders roles breaks every widget that reads them.</li>
</ul>

<hr>

<h2 id="layouts">Layouts</h2>

<h3 id="layout-location">Location</h3>

<p>Place layout files in the platform layouts directory (config dir +
<code>layouts</code>):</p>

<pre><code>~/.config/xtop/layouts/*.jsonc          (Linux)
~/Library/Application Support/xtop/layouts/*.jsonc   (macOS)
%APPDATA%\xtop\layouts\*.jsonc          (Windows)
</code></pre>

<p>Both <code>.jsonc</code> and <code>.json</code> extensions are accepted.</p>

<h3 id="layout-format">Format</h3>

<p>A layout is a recursive tree of <strong>splits</strong> and <strong>widgets</strong>:</p>

<pre><code>LayoutDef
 ├── name: string
 └── root: Area
      ├── direction: "horizontal" | "vertical"
      ├── size: constraint (optional, defaults to "*")
      └── areas: [Area, ...]
           ├── Area with "widget" → leaf node (renders a widget)
           └── Area with "direction" → nested split
</code></pre>

<h3 id="size-constraints">Size Constraints</h3>

<table>
  <thead>
    <tr>
      <th>Syntax</th>
      <th>Meaning</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>"*"</code> or omitted</td>
      <td>Fill remaining space</td>
    </tr>
    <tr>
      <td><code>3</code> (number)</td>
      <td>Fixed <em>n</em> rows/columns</td>
    </tr>
    <tr>
      <td><code>"45%"</code></td>
      <td>Percentage of parent</td>
    </tr>
  </tbody>
</table>

<h3 id="available-widgets">Available Widgets</h3>

<table>
  <thead>
    <tr>
      <th>Widget</th>
      <th>Description</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>header</code></td>
      <td>System info bar (uptime, load, keys)</td>
    </tr>
    <tr>
      <td><code>cpu</code></td>
      <td>Per-core CPU usage gauges</td>
    </tr>
    <tr>
      <td><code>memory</code></td>
      <td>RAM + Swap gauges + RAM history chart</td>
    </tr>
    <tr>
      <td><code>storage</code></td>
      <td>Disk usage gauges per mount point</td>
    </tr>
    <tr>
      <td><code>network</code></td>
      <td>Network RX/TX totals and speeds</td>
    </tr>
    <tr>
      <td><code>processes</code></td>
      <td>Process table with search filter</td>
    </tr>
    <tr>
      <td><code>disk_io</code></td>
      <td>Disk read/write speeds</td>
    </tr>
    <tr>
      <td><code>summary</code></td>
      <td>Compact aggregate panel: load, CPU/memory gauges, process counts and uptime</td>
    </tr>
    <tr>
      <td><code>sensors</code></td>
      <td>Per-core temperature grid with load history</td>
    </tr>
    <tr>
      <td><code>battery</code></td>
      <td>Battery charge gauges (runtime widget or plugin)</td>
    </tr>
    <tr>
      <td><code>gpu</code></td>
      <td>GPU usage gauges (runtime widget or plugin)</td>
    </tr>
  </tbody>
</table>

<p>The native pack ships <code>header</code>, <code>cpu</code>,
<code>memory</code>, <code>storage</code>, <code>network</code>,
<code>processes</code>, <code>summary</code>, <code>sensors</code> and
<code>disk_io</code> as plain Rust with no WASM, addon API or
<code>xtop-*</code> dependency. <code>battery</code> and <code>gpu</code>
require a runtime widget addon or plugin.</p>

<h3 id="layout-examples">Examples</h3>

<h4>Simple custom layout</h4>

<p>A minimal three-row layout: header, CPU, and processes.</p>

<pre><code>{
    // "monitor" — CPU top-half, processes bottom-half
    "name": "monitor",
    "root": {
        "direction": "vertical",
        "areas": [
            { "widget": "header", "size": 3 },
            { "widget": "cpu", "size": "55%" },
            { "widget": "processes", "size": "*" }
        ]
    }
}</code></pre>

<h4>Complex nested layout</h4>

<p>A full dashboard with a horizontal split in the middle section:</p>

<pre><code>{
    "name": "my-dashboard",
    "root": {
        "direction": "vertical",
        "areas": [
            { "widget": "header", "size": 3 },
            {
                "direction": "horizontal",
                "size": "50%",
                "areas": [
                    { "widget": "cpu", "size": "60%" },
                    {
                        "direction": "vertical",
                        "size": "40%",
                        "areas": [
                            { "widget": "network", "size": "50%" },
                            { "widget": "disk_io", "size": "50%" }
                        ]
                    }
                ]
            },
            { "widget": "processes", "size": "*" }
        ]
    }
}</code></pre>

<h3 id="starter-layouts">Starter Layouts</h3>

<p>Only the native <code>Base</code> layout (a single <code>base</code>
widget drawn from sinf data) is embedded in the binary. The other default
layouts, including <code>Dashboard</code>, and the community layouts are
catalog assets under <code>github.com/xtop-cli/layouts</code>. Install them with
<code>xtop layout download &lt;name&gt;</code> (or <code>xtop config download
--all</code>); they land in the platform layouts directory (see <a
href="#layout-location">Location</a>) with version, author and license
metadata. <code>xtop layout install &lt;name&gt;</code> is an alias for
<code>download</code>. Validate a local file with <code>xtop layout check
&lt;file&gt;</code>. Their historical widget names resolve through the
compiled-in native pack, so they render without WASM; runtime widgets are
optional overrides.</p>

<p>A layout file whose <code>name</code> matches an installed layout <strong>overrides it</strong> (e.g.
edit <code>base.jsonc</code> to customize the embedded Base layout). Files with new names show up as
extra layouts.</p>

<p><strong>Mode layouts:</strong> <code>dashboard</code>, <code>vertical</code>, <code>horizontal</code>, <code>cpu_focus</code>, <code>memory_focus</code>, <code>network_focus</code>, <code>process_focus</code> — these seven are addon layouts that map to the layout modes.</p>

<p><strong>Opt-in addon:</strong> <code>process_tree</code> (<code>Process Tree</code>) renders the processes widget as a parent/child tree with <code>└─</code>/<code>├─</code> connectors. It is not a default and is installed with <code>xtop layout download process_tree</code>.</p>

<p><strong>Preset extras:</strong> <code>detail_dashboard</code>, <code>detail_network</code>, <code>detail_processes</code> — detail-focused layouts appended after the modes (not modes themselves; they are selected by name). They exercise per-widget display options (CPU basis on <code>processes</code>, <code>cores</code>/<code>show_freq</code> on <code>cpu</code>, <code>ifaces</code> on <code>network</code>); see the per-widget options section below.</p>

<h3 id="cycling-order">Cycling Order</h3>

<ol>
  <li>The embedded native <code>Base</code> layout</li>
  <li>Installed mode layouts (Dashboard → Vertical → Horizontal → CPU Focus → Memory Focus → Network Focus → Process Focus)</li>
  <li>Preset extras (<code>Detail Dashboard</code> → <code>Detail Network</code> → <code>Detail Processes</code>)</li>
  <li>Any custom layout from the platform layouts directory with a new name (filesystem order)</li>
  <li>Custom files that reuse a built-in <code>name</code> override that built-in in place (no duplicates)</li>
  <li>Wraps back to Base</li>
</ol>

<p>Press <kbd>l</kbd> to cycle forward through all available layouts.</p>

<h3 id="layout-notes">Notes</h3>

<ul>
  <li>If a widget name in your layout is not provided by the native pack or a runtime widget addon/plugin, that area is skipped and xtop prints a one-time warning to stderr (<code>xtop: layout '&lt;layout&gt;' references unknown widget '&lt;name&gt;'</code>).</li>
  <li>Nested splits can be arbitrarily deep, but very deep nesting may overflow small terminals.</li>
  <li>The terminal must be at least 40×8 for any layout to render; smaller terminals show a warning.</li>
  <li>Very small terminals (under 60×14) fall back to a minimal hardcoded layout (CPU + Memory gauges + process list).</li>
</ul>

<h3 id="glyph-style">Widget glyph style</h3>

<p>Charts (CPU/Memory/Network) and widget borders are drawn with glyph styles
you can change in <code>config.json</code> under the <code>style</code> key (see
<a href="configuration.md">configuration.md</a>):</p>

<pre><code>{
  "theme": "x",
  "style": {
    "charset": "block",
    "borders": "ascii",
    "widgets": {
      "cpu": { "charset": "bar" },
      "network": { "borders": "double" }
    }
  }
}</code></pre>

<ul>
  <li><code>charset</code>: <code>braille</code> (default), <code>dot</code>, <code>block</code>, <code>half_block</code>, <code>bar</code>.</li>
  <li><code>borders</code>: <code>native</code> (default; the classic single-line box-drawing frame), <code>rounded</code>, <code>double</code>, <code>plain</code> and <code>ascii</code> (both plain and ascii draw a pure ASCII <code>+-|</code> frame).</li>
  <li><code>widgets</code>: per-widget overrides. Keys are the widget names layouts
      use: <code>header</code>, <code>cpu</code>, <code>memory</code>, <code>storage</code>,
      <code>network</code>, <code>processes</code>, <code>disk_io</code>,
      <code>summary</code>, <code>sensors</code>, <code>battery</code>, <code>gpu</code>.
      Each entry accepts <code>charset</code>, <code>borders</code> and an optional
      <code>pack</code> (pack name to render that name with; <code>"default"</code>
      or an unknown label resolves the compiled-in native pack, which provides
      <code>base</code> and the historical widget names). Runtime widget addons
      register by manifest name and override pack renderers by name.
      A global <code>style.pack</code> sets the pack for every widget without a
      per-widget override.</li>
</ul>

<p>Glyph styles only change the look: the data behind each widget is drawn by
the native pack renderers or by a runtime widget addon (see
<a href="plugin.md">plugin.md</a> for how a plugin adds completely new
renderers, which take precedence over the native pack).</p>

<h3 id="per-widget-display-options">Per-widget display options</h3>

<p>Beyond glyph style, every widget <em>instance</em> in a layout file can carry
an <code>options</code> JSON object that refines how that instance draws its
data. The layout format accepts it on widget nodes as an opaque passthrough
(see the layouts repo, <code>docs/layout-schema.md</code>, section "Widget
<code>options</code>"):</p>

<pre><code>{
  "name": "My Layout",
  "root": {
    "direction": "vertical",
    "areas": [
      { "widget": "header", "size": 3 },
      { "widget": "cpu", "size": "60%", "options": { "cores": "all" } },
      { "widget": "processes", "size": "*" }
    ]
  }
}</code></pre>

<ul>
  <li>The kernel forwards each node's <code>options</code> object to the
      widget's renderer while that instance is drawn (via
      <code>WidgetState::widget_options</code> in the widget-api contract).
      Multiple instances of the same widget in one layout can carry
      different options.</li>
  <li>No <code>options</code> key (or <code>null</code>) means the widget
      renders exactly as before this feature — the defaults preserve the
      current behavior byte-for-byte. Only documented keys refine a widget;
      unknown keys are ignored.</li>
  <li>Recognized keys are documented per widget in the widgets repo
      (<code>docs/widgets.md</code>) as the UX milestones land them. The
      shipped Detail presets showcase the first wave: the
      <code>processes</code>
      CPU basis (<code>cpu</code>: <code>"total"</code>/<code>"both"</code>),
      the <code>cpu</code> core/frequency keys
      (<code>cores</code>, <code>show_freq</code>) and the
      <code>network</code> interface list (<code>ifaces</code>). Until a
      widget documents a key, that key is inert (DR-UX2 defaults).</li>
  <li>Fullscreen and minimal views look the options up by widget name in the
      current layout (first matching node); when the layout has no such node
      they use the defaults.</li>
  <li>Plugin widget renderers see the plugin <code>HostState</code>, not
      <code>WidgetState</code>: layout <code>options</code> are not forwarded
      to plugins.</li>
</ul>

<hr>

<h2 id="widget-packs">Widget Addons (runtime packs)</h2>

<p>Runtime widget addons are installed as a sandboxed <code>.wasm</code>
module plus a <code>manifest.json</code> with <code>"kind": "widget"</code>.
The compile-time renderer contract for pack authors is the published
<code>xtop-widget-api</code> (legacy 0.1.1 SDK); kernel-independent guests
use the widget wire types in <code>xtop-addon-api::widget</code> and the
<code>xtop-wasm-guest</code> SDK from the plugins repository. The kernel ships a compiled-in native pack with
<code>base</code> and the historical widget renderers, written in plain Rust
without WASM or runtime API dependencies. Runtime widget
addons and plugins are optional and override pack renderers by name; the
base build does not link a separate pack crate.</p>

<table>
  <thead>
    <tr><th>Command</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>xtop widget install &lt;path|git-url&gt;</code></td>
      <td>Build and install a widget addon from a local directory or git repository</td>
    </tr>
    <tr>
      <td><code>xtop widget install --binary &lt;url&gt; --manifest &lt;path|url&gt; [--sha256 &lt;hex&gt;]</code></td>
      <td>Install a precompiled <code>wasm_v1</code> module and its manifest</td>
    </tr>
    <tr>
      <td><code>xtop widget list</code></td>
      <td>List installed widget addons</td>
    </tr>
    <tr>
      <td><code>xtop widget remove &lt;id&gt;</code></td>
      <td>Remove one installed widget addon</td>
    </tr>
  </tbody>
</table>

<p><code>xtop widget install</code> validates the manifest and rejects a
<code>kind</code> other than <code>widget</code> before building or staging.
A source with a root <code>Cargo.toml</code> builds for
<code>wasm32-unknown-unknown</code>; sources without one must already contain
the manifest and module. The addon is installed under
<code>~/.config/xtop/widget/&lt;id&gt;/</code>; the kernel never edits its own
<code>Cargo.toml</code> or pack table. Place the widget names from the guest
manifest in a layout file; <code>style.pack</code> /
<code>style.widgets.&lt;name&gt;.pack</code> select a compiled pack label
(<code>"default"</code> is the native pack), and runtime widget addons are
referenced by their manifest name and override pack renderers by name.
Authoring guidance (the pack contract, renderer
registration and options) lives in the widgets repo docs
(<code>docs/authoring.md</code>, <code>docs/widgets.md</code>).</p>

<hr>

<h2 id="runtime-widgets">Runtime Widgets (WASM / Process Addons)</h2>

<p>Besides the compiled-in native pack, xtop loads
<strong>runtime widgets</strong>: code that is not compiled into the kernel
and is loaded from the user config directory at startup. The WASM engine
lives in the optional native provider layer <code>wasm</code>
(<code>xtop layer install wasm</code>, repo
<code>https://github.com/xtop-layers/wasm</code>); the kernel contains only
the generic provider bridge and does not link wasmi. Plugin, effect and
extension addons use the helper-process protocol (or <code>wasm_v1</code>
via the provider). The native pack renderers never use WASM.</p>

<table>
  <thead>
    <tr><th>Feature</th><th>Source</th><th>Directory</th><th>Isolation</th></tr>
  </thead>
  <tbody>
    <tr>
      <td>WASM widget host (external helper)</td>
      <td>Widget addons with <code>kind = widget</code>, <code>protocol = wasm_v1</code></td>
      <td><code>widget/&lt;id&gt;/</code>; legacy bare <code>wasm/</code> (override <code>XTOP_WASM_DIR</code>)</td>
      <td>provider layer <code>wasm</code> (wasmi): fuel budget per call, 64&nbsp;MiB memory cap, no host imports except <code>host.log</code></td>
    </tr>
    <tr>
      <td>Process addons</td>
      <td>Plugin, effect and extension addons over line-delimited JSON</td>
      <td><code>plugin/&lt;id&gt;/</code>, <code>effect/&lt;id&gt;/</code>, <code>extension/&lt;id&gt;/</code></td>
      <td>The process boundary itself (user permissions); requests use per-call timeouts</td>
    </tr>
  </tbody>
</table>

<p>Install a widget addon with
<code>xtop widget install &lt;path|git-url&gt;</code> (a root
<code>Cargo.toml</code> builds for <code>wasm32-unknown-unknown</code>) or
<code>xtop widget install --binary &lt;url&gt; --manifest &lt;path|url&gt;</code>.
<code>xtop addon install --source/--binary</code> remains the generic form.</p>

<p>Install the provider layer with <code>xtop layer install wasm</code>
(built from the <code>xtop-layers/wasm</code> repo or downloaded prebuilt).
Without it, <code>wasm_v1</code> widgets/addons and <code>runtime: wasm</code>
layers do not run; xtop prints
<code>no runtime provider for 'wasm'; install one with 'xtop layer install wasm'</code>
and the native pack keeps running.</p>

<p>Runtime widgets register through the plugin widget path, so they keep
precedence over the native pack renderers and can replace any widget name. Layouts reference
them by the <code>name</code> in the guest manifest (for example
<code>wasm-clock</code>). A guest is called once per tick and its draw list
is cached and replayed at render time, so a slow guest can never stall a
frame; WASM modules hot-reload when their file changes and process addons
keep their last good frame when they time out or fail.</p>

<p>Working examples ship in the plugins repo: Rust and C WASM guests under
<code>examples/wasm/</code> (clock, CPU gauge + sparkline, process table,
load statistics) and Lua/Python/Node helper widgets under
<code>examples/external/</code>. The external examples target the legacy
<code>xtop-plugin-external</code> helper host, which the standard kernel does
not link; WASM guests are the supported runtime widget path. The full
contracts — guest ABI, draw-list operations, state snapshot fields and the
external descriptor format — live in <code>docs/wasm-widgets.md</code> and
<code>docs/external-widgets.md</code> of that repo.</p>

<h2 id="licensing">Licensing of addons and layers</h2>

<p>Official repositories under <code>xtop-cli</code> and
<code>xtop-layers</code> are distributed under <code>GPL-3.0-or-later</code>
unless a file records another license; Xscriptor-authored material is GPL
and contributions remain under the license chosen by their authors (see each
repository's <code>LICENSE</code> note). Third-party plugins, widgets,
effects, extensions, themes, layouts and layers are independent works: they
interact with xtop through the documented JSON protocols (and, for native
addons and layers, as separate processes) and are <strong>not</strong>
required to be licensed under GPL-3.0-or-later. Their authors choose their
own license. Installing or writing an addon or layer does not subject it to
xtop's license. Xscriptor-authored themes for xtop in
<code>xtop-cli/themes</code> are GPL-3.0-or-later; themes contributed or
created by other authors keep the license chosen by their author (recorded in
the catalog <code>license</code> field).</p>

<hr>

<p align="center">
  <a href="../README.md">← Back to README</a>
</p>
