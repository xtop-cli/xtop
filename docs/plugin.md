<h1>Plugin System</h1>

<p>xtop loads <strong>plugins</strong> as runtime addons: extra functionality
shipped as an entrypoint plus a <code>manifest.json</code>. The shared data
model, addon manifest/kinds/protocols and widget wire types live in the
protocol-only <code>xtop-addon-api</code> crate (<code>0.0.1</code>, in the
<code>api</code> repo); the kernel links it and its internal plugin host
interfaces live in <code>core/plugins/runtime</code>. The four older
<code>0.1.1</code> crates (<code>xtop-plugin-api</code>,
<code>xtop-widget-api</code>, <code>xtop-effect-api</code>,
<code>xtop-extension-api</code>) remain legacy author SDKs. The base build
compiles no plugin in: the normal path is a runtime
<code>process_json_v1</code> addon installed under
<code>~/.config/xtop/plugin/&lt;id&gt;/</code> with
<code>xtop plugin install</code>, or a <code>wasm_v1</code> guest routed
through the installed <code>wasm</code> provider layer. See
<a href="multi-repo.md">multi-repo.md</a> for the ecosystem layout.</p>

<p>The base build needs no plugin or extension:</p>

<pre><code>cargo build --release</code></pre>

<hr>

<h2 id="architecture">Architecture</h2>

<p>The plugin system has four kernel components:</p>

<table>
  <thead>
    <tr><th>Component</th><th>Kernel location</th><th>Purpose</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>Plugin</code> trait + contract types</td>
      <td><code>src/core/plugins/runtime</code> (internal host interface; shared model in <code>xtop-addon-api::model</code>)</td>
      <td>Interface every plugin implements; manifest, capabilities, errors, data model</td>
    </tr>
    <tr>
      <td><code>PluginManager</code></td>
      <td><code>src/core/plugins/manager.rs</code></td>
      <td>Registers, ticks and dispatches events to plugins</td>
    </tr>
    <tr>
      <td><code>HostState</code> impl</td>
      <td><code>src/core/state/host.rs</code></td>
      <td>Kernel-side view of the live state plugins may touch</td>
    </tr>
    <tr>
      <td><code>CompositeProvider</code></td>
      <td><code>src/core/providers/composite.rs</code></td>
      <td>Merges the kernel provider with plugin data providers</td>
    </tr>
  </tbody>
</table>

<p>Plugins never depend on the kernel: they see state only through
<code>PluginContext</code>, which is built over the <code>HostState</code> trait.
Plugin widgets render over <code>&amp;dyn HostState</code> through
<code>PluginWidget</code> (kernel-internal host type; legacy SDK exposes the old path), distinct from the widget-pack registration in
<code>xtop-widget-api</code>, which draws over <code>WidgetState</code>.</p>

<hr>

<h2 id="the-plugin-trait">The <code>Plugin</code> Trait</h2>

<pre><code>pub trait Plugin: Debug + Send {
    fn manifest(&amp;self) -&gt; PluginManifest;
    fn on_enable(&amp;mut self, ctx: &amp;mut PluginContext) -&gt; Result&lt;(), PluginError&gt;;
    fn on_disable(&amp;mut self, ctx: &amp;mut PluginContext) -&gt; Result&lt;(), PluginError&gt;;
    fn on_tick(&amp;mut self, ctx: &amp;mut PluginContext) -&gt; Result&lt;(), PluginError&gt;;
    fn on_key(&amp;mut self, ctx: &amp;mut PluginContext, key: &amp;str) -&gt; Result&lt;bool, PluginError&gt;;
    fn data_provider(&amp;self) -&gt; Option&lt;Box&lt;dyn SystemDataProvider&gt;&gt;;
    fn widget(&amp;self) -&gt; Option&lt;PluginWidget&gt;;
    fn execute(&amp;mut self, ctx: &amp;mut PluginContext, action: &amp;str, params: &amp;str)
        -&gt; Result&lt;String, PluginError&gt;;
}</code></pre>

<p>All methods except <code>manifest()</code> have default implementations, so a
minimal plugin only declares its manifest.</p>

<table>
  <thead>
    <tr><th>Method</th><th>Default</th><th>Called When</th></tr>
  </thead>
  <tbody>
    <tr><td><code>manifest()</code></td><td>required</td><td>Any time metadata is needed</td></tr>
    <tr><td><code>on_enable()</code></td><td>no-op</td><td>Plugin is registered at startup</td></tr>
    <tr><td><code>on_disable()</code></td><td>no-op</td><td>xtop shuts down</td></tr>
    <tr><td><code>on_tick()</code></td><td>no-op</td><td>Every update cycle (~1s by default)</td></tr>
    <tr><td><code>on_key()</code></td><td><code>false</code></td><td>Key press in Normal mode (returns <code>true</code> to consume)</td></tr>
    <tr><td><code>data_provider()</code></td><td><code>None</code></td><td>Startup (merged into the CompositeProvider)</td></tr>
    <tr><td><code>widget()</code></td><td><code>None</code></td><td>After every tick (refreshes the plugin widget map)</td></tr>
    <tr><td><code>execute()</code></td><td><code>UnknownAction</code></td><td>External agent (AI or CLI) invokes a command</td></tr>
  </tbody>
</table>

<h3 id="pluginmanifest">PluginManifest</h3>

<p>Each plugin declares its identity and needs in
<code>manifest().capabilities</code>:</p>

<ul>
  <li><code>ReadSystemInfo</code> -- read system metrics</li>
  <li><code>KillProcesses</code> -- terminate processes</li>
  <li><code>ModifyConfig</code> -- change themes, layouts, thresholds, intervals</li>
  <li><code>RenderWidgets</code> -- register custom TUI widgets</li>
  <li><code>Custom(String)</code> -- anything not covered above</li>
</ul>

<h3 id="plugincontext">PluginContext</h3>

<p>Safe, limited access to application state. Capability-gated reads return
<code>Result</code>; writes require the matching capability and fail with a
<code>PluginError::Recoverable</code> otherwise:</p>

<pre><code>ctx.snapshot()?                 // Full SystemSnapshot (needs ReadSystemInfo)
ctx.top_processes(n)?           // Top n processes by CPU, sorted desc
ctx.system_info()?              // Hostname, OS, kernel (needs ReadSystemInfo)
ctx.kill_process(pid)?          // Kill process by PID (needs KillProcesses)
ctx.set_alert_thresholds(cpu, mem, disk)?  // (needs ModifyConfig)
ctx.set_theme_by_name("tokio")? // (needs ModifyConfig)
ctx.set_layout_by_name("CPU Focus")?       // (needs ModifyConfig)
ctx.set_update_interval(500)?   // (needs ModifyConfig)
ctx.alerts()                    // Current alert thresholds
ctx.config()                    // Theme, layout, interval, hostname
ctx.data_dir()                  // Host-provided plugin data dir</code></pre>

<hr>

<h2 id="data-providers">Data Providers</h2>

<p>The kernel samples the system with its own provider
(<code>SinfProvider</code> in <code>src/core/providers/sinf/</code>) and composes
plugin providers through <code>CompositeProvider</code>:</p>

<ul>
  <li><code>refresh_all()</code> refreshes the primary provider and every extra</li>
  <li><code>snapshot()</code> delegates to the primary</li>
  <li><code>disk_io()</code>, <code>batteries()</code>, <code>gpu_info()</code> and
      <code>system_info()</code> use the primary result when non-empty, otherwise
      the first non-empty extra provider result</li>
  <li><code>kill_process()</code> tries the primary first, then the extras</li>
</ul>

<hr>

<h2 id="widget-registration">Plugin Widgets</h2>

<p>A plugin can register one custom widget via <code>widget()</code>. The render
closure receives the plugin view of the state (<code>&amp;dyn HostState</code>)
and draws with plain ratatui:</p>

<pre><code>fn widget(&amp;self) -&gt; Option&lt;PluginWidget&gt; {
    Some(PluginWidget {
        name: "demo".to_string(),
        render: Arc::new(|f, state, area| {
            // Draw using ratatui; `state` is &amp;dyn HostState.
        }),
    })
}</code></pre>

<p>Custom widgets are placed in layouts by name in JSONC layout files:</p>

<pre><code>{
    "name": "my-layout",
    "root": {
        "direction": "vertical",
        "areas": [
            { "widget": "header", "size": 3 },
            { "widget": "demo", "size": "30%" },
            { "widget": "processes", "size": "*" }
        ]
    }
}</code></pre>

<p>Plugin widgets take precedence over the internal renderer with the same
name (the kernel resolves plugin widgets first at render time). A layout
referencing a name no renderer and no plugin provides prints a one-time
warning to stderr.</p>

<hr>

<h2 id="cli-commands">CLI Commands</h2>

<table>
  <thead>
    <tr><th>Command</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>xtop plugin install &lt;path|git-url&gt;</code></td>
      <td>Build and install a runtime plugin addon; the positional argument is a shortcut for <code>--source</code></td>
    </tr>
    <tr>
      <td><code>xtop plugin install --binary &lt;url&gt; --manifest &lt;path|url&gt; [--sha256 &lt;hex&gt;]</code></td>
      <td>Install a precompiled <code>process_json_v1</code> entrypoint and its manifest</td>
    </tr>
    <tr>
      <td><code>xtop plugin list</code></td>
      <td>List installed plugin addons and their declared actions</td>
    </tr>
    <tr>
      <td><code>xtop plugin remove &lt;id&gt;</code></td>
      <td>Remove one installed plugin addon</td>
    </tr>
    <tr>
      <td><code>xtop effect|widget|extension install|list|remove ...</code></td>
      <td>The same commands scoped to effect, widget or extension addons</td>
    </tr>
    <tr>
      <td><code>xtop addon ...</code></td>
      <td>Generic runtime addon interface across every kind</td>
    </tr>
  </tbody>
</table>

<h3 id="install-flow">Install Flow (real behavior)</h3>

<p><code>xtop plugin install</code> installs into the user config root; it
does <strong>not</strong> edit the kernel source, <code>Cargo.toml</code> or
the compiled binary:</p>

<ol>
  <li>Reads <code>manifest.json</code> from the local directory or a shallow git clone</li>
  <li>Validates schema, id, version and protocol, and verifies <code>kind == plugin</code> before building or staging</li>
  <li>Runs <code>cargo build --release</code> when the source contains a <code>Cargo.toml</code>, or uses the supplied entrypoint with <code>--binary</code></li>
  <li>Stages the manifest and entrypoint under <code>~/.config/xtop/plugin/&lt;id&gt;/</code> and renames the directory atomically</li>
  <li>Marks <code>process_json_v1</code> entrypoints executable on unix; WASM modules stay data files</li>
</ol>

<pre><code>xtop plugin install https://github.com/you/xtop-plugin-example
xtop plugin install ./my-plugin
xtop plugin install --binary https://example.invalid/tool --manifest ./manifest.json --sha256 &lt;hex&gt;
xtop plugin list
xtop plugin remove example</code></pre>

<p><code>--force</code> replaces an existing addon. A manifest whose
<code>kind</code> is not <code>plugin</code> fails before anything is built
or staged. The generic <code>xtop addon install/list/remove</code> commands
keep working across every runtime addon kind.</p>

<hr>

<h2 id="extensions">Extensions</h2>

<p>Extensions are <code>process_json_v1</code> addons installed under
<code>~/.config/xtop/extension/</code> with
<code>xtop extension install</code>. Process actions run through
<code>xtop addon run</code>; the standard kernel does not provide server-style
hosting (the server-style contract remains for external hosts).</p>

<h3 id="addon-actions">Addon Actions</h3>

<p>Plugins, widgets and extensions can declare discoverable actions in their
<code>manifest.json</code>. The key is optional and lives outside the
internal manifest contract, so old addons keep working:</p>

<pre><code>{
  "id": "demo",
  "actions": [
    "ping",
    {"name": "summary", "description": "Show summary", "params": "{}"}
  ]
}</code></pre>

<p><code>xtop addon inspect &lt;id&gt;</code> prints the manifest and action
list, <code>xtop addon actions [id]</code> lists actions, and
<code>xtop addon run &lt;id&gt; &lt;action&gt; [params]</code> executes one
(the alias <code>execute</code> is equivalent). Widget addons default to
<code>status</code>, <code>render</code> and <code>reload</code> when they
declare no actions.</p>

<p>The TUI exposes the same surface: <kbd>/</kbd> or <kbd>ctrl+p</kbd>
(also a click) opens the command bar; <strong>Addons</strong> opens
plugin/extension actions or previews widgets, <strong>Effects</strong>
applies an effect live, and <strong>Widgets</strong> previews any installed
widget fullscreen. The custom-action row accepts any action name and
optional params.</p>

<hr>

<h2 id="runtime-widgets">Runtime Widgets: WASM and Process Addons</h2>

<p>Widgets are runtime addons: the optional <code>wasm</code> provider layer
loads sandboxed <code>.wasm</code> widgets with wasmi (fuel and memory
limits, hot reload). The kernel does not link wasmi; it talks to the provider
layer through the generic JSON-line bridge. Without the provider layer,
<code>wasm_v1</code> widgets are skipped with an
<code>xtop layer install wasm</code> hint and the rest of the base keeps
running. Plugins and effects use the line-delimited JSON process protocol,
so any language with a runtime can provide them (<code>wasm_v1</code> guests
are also routed through the provider).</p>

<p>Runtime widgets register through the same plugin widget path as
plugin-provided widgets, keep precedence over the internal renderer, and are
referenced in layouts by the name in their manifest. See
<a href="customization.md#runtime-widgets">customization.md
(&ldquo;Runtime Widgets&rdquo;)</a> for directories and examples;
<code>xtop widget install</code> installs them and
<code>xtop widget list</code> scopes the listing to widget addons.</p>

<hr>

<h2 id="adding-a-plugin-manually">Authoring and Installing a Plugin</h2>

<ol>
  <li>
    <p>Create a repository with a <code>manifest.json</code> and an
    executable entrypoint (or a binary built by its <code>Cargo.toml</code>):</p>
    <pre><code>{
  "schema": 1,
  "id": "example",
  "name": "Example",
  "version": "0.1.0",
  "kind": "plugin",
  "protocol": "process_json_v1",
  "entrypoint": "entrypoint.sh",
  "description": "Example runtime plugin",
  "actions": ["ping"]
}</code></pre>
  </li>
  <li>
    <p>Install it from the local checkout or its git URL:</p>
    <pre><code>xtop plugin install ./example
xtop plugin install https://github.com/you/xtop-plugin-example</code></pre>
    <p>For a precompiled entrypoint use
    <code>--binary &lt;url&gt; --manifest &lt;path|url&gt; [--sha256 &lt;hex&gt;]</code>.
    The command rejects a manifest whose <code>kind</code> is not
    <code>plugin</code> before installing anything.</p>
  </li>
  <li>
    <p>Verify and run it:</p>
    <pre><code>xtop plugin list
xtop addon inspect example
xtop addon run example ping</code></pre>
  </li>
</ol>

<p>Contract details for plugin authors (manifest, capabilities, error types,
widgets) live in the api repo docs. The kernel does not link those crates;
the published contracts and the runtime JSON protocol are the interface.</p>

<h2>Licensing</h2>

<p>Official xtop repositories are <code>GPL-3.0-or-later</code>. Third-party
plugin addons are separate programs that speak the documented JSON process
protocol, so their authors choose their own license; they are not bound by
xtop's license. The same applies to widgets, effects, extensions, themes,
layouts and layers, whether installed from a repository or written by
hand.</p>

<p align="center">
  <a href="../README.md">Back to README</a>
</p>
