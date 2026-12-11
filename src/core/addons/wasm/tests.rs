//! External-host tests: fake sessions for the adapter and a real shell host
//! for the line protocol. No wasmi or WAT is linked by the kernel tests.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::client::{ProcessHost, Session};
use super::contract;
use super::host::{Launcher, WasmWidgetPlugin};
use super::replay::snapshot_to_contract;
use crate::core::plugin_contract::{
    AlertThresholds, HostState, Plugin, PluginCapability, PluginContext, RuntimeConfig, SystemInfo,
    SystemSnapshot,
};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

fn temp_path(label: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let counter = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "xtop-wasm-{label}-{}-{stamp}-{counter}",
        std::process::id()
    ))
}

struct FakeHost {
    snapshot: SystemSnapshot,
}

impl FakeHost {
    fn new() -> Self {
        Self {
            snapshot: SystemSnapshot::default(),
        }
    }
}

impl HostState for FakeHost {
    fn snapshot(&self) -> SystemSnapshot {
        self.snapshot.clone()
    }

    fn system_info(&self) -> SystemInfo {
        self.snapshot.sys_info.clone()
    }

    fn kill_process(&mut self, _pid: u32) -> bool {
        false
    }

    fn set_alert_thresholds(&mut self, _cpu: f64, _mem: f64, _disk: f64) {}

    fn alerts(&self) -> AlertThresholds {
        AlertThresholds {
            cpu_high: 90.0,
            mem_high: 90.0,
            disk_high: 90.0,
        }
    }

    fn config(&self) -> RuntimeConfig {
        RuntimeConfig {
            theme: "tokio".into(),
            layout: "Base".into(),
            interval_ms: 1000,
            hostname: "test-box".into(),
        }
    }

    fn set_theme_by_name(&mut self, _name: &str) -> bool {
        false
    }

    fn set_layout_by_name(&mut self, _name: &str) -> bool {
        false
    }

    fn set_update_interval_ms(&mut self, _ms: u64) {}
}

#[derive(Default)]
struct Counters {
    renders: usize,
    shutdowns: usize,
    fail: bool,
}

struct FakeSession {
    manifest: contract::Manifest,
    draw: contract::DrawList,
    counters: Arc<Mutex<Counters>>,
}

impl FakeSession {
    fn new(name: &str, text: &str, counters: Arc<Mutex<Counters>>) -> Self {
        Self {
            manifest: contract::Manifest {
                name: name.into(),
                version: "1.2.3".into(),
                description: "fake widget".into(),
                max_processes: 7,
                api: contract::ABI_VERSION.into(),
                ..contract::Manifest::default()
            },
            draw: contract::DrawList {
                ops: vec![contract::Op::Text {
                    rect: contract::Rect::full(20, 1),
                    spans: vec![contract::Span::new(text)],
                    align: contract::Align::Left,
                    wrap: false,
                }],
            },
            counters,
        }
    }
}

impl Session for FakeSession {
    fn manifest(&mut self) -> Result<contract::Manifest, String> {
        Ok(self.manifest.clone())
    }

    fn render(&mut self, _state: &contract::State) -> Result<contract::DrawList, String> {
        let mut counters = self
            .counters
            .lock()
            .map_err(|_| "counter lock".to_string())?;
        counters.renders += 1;
        if counters.fail {
            return Err("render failed".to_string());
        }
        Ok(self.draw.clone())
    }

    fn shutdown(&mut self) {
        if let Ok(mut counters) = self.counters.lock() {
            counters.shutdowns += 1;
        }
    }
}

enum Launch {
    Session(Box<dyn Session>),
    Fail(String),
}

fn scripted_launcher(actions: Vec<Launch>) -> Launcher {
    let queue = Arc::new(Mutex::new(VecDeque::from(actions)));
    Arc::new(move |_module| match queue.lock() {
        Ok(mut queue) => match queue.pop_front() {
            Some(Launch::Session(session)) => Ok(session),
            Some(Launch::Fail(error)) => Err(error),
            None => Err("no scripted session left".to_string()),
        },
        Err(_) => Err("launcher lock poisoned".to_string()),
    })
}

fn context<'a>(host: &'a mut FakeHost) -> PluginContext<'a> {
    PluginContext::new(
        host,
        PathBuf::from("/tmp/xtop-wasm-test"),
        vec![PluginCapability::ReadSystemInfo],
    )
}

fn draw_text(plugin: &mut WasmWidgetPlugin, host: &mut FakeHost) -> String {
    let mut ctx = context(host);
    let json = plugin.execute(&mut ctx, "render", "").unwrap();
    let list: contract::DrawList = serde_json::from_str(&json).unwrap();
    match &list.ops[0] {
        contract::Op::Text { spans, .. } => spans[0].text.clone(),
        other => panic!("expected a text op, got {other:?}"),
    }
}

fn sample_state() -> contract::State {
    contract::State {
        tick: 1,
        unix_time: 0,
        width: 10,
        height: 1,
        config: contract::RuntimeConfig {
            theme: "test".into(),
            layout: "Base".into(),
            interval_ms: 1000,
            hostname: "test".into(),
        },
        alerts: contract::Alerts {
            cpu_high: 90.0,
            mem_high: 90.0,
            disk_high: 90.0,
        },
        snapshot: snapshot_to_contract(&SystemSnapshot::default(), 10),
    }
}

#[test]
fn manifest_is_built_with_widget_capabilities() {
    let counters = Arc::new(Mutex::new(Counters::default()));
    let session = FakeSession::new("fake-widget", "hello", counters.clone());
    let plugin = WasmWidgetPlugin::load_with(
        &temp_path("manifest"),
        scripted_launcher(vec![Launch::Session(Box::new(session))]),
    )
    .unwrap();

    let manifest = plugin.manifest();
    assert_eq!(manifest.id, "fake-widget");
    assert_eq!(manifest.name, "fake-widget");
    assert_eq!(manifest.version, "1.2.3");
    assert_eq!(manifest.description, "fake widget");
    assert!(manifest
        .capabilities
        .contains(&PluginCapability::ReadSystemInfo));
    assert!(manifest
        .capabilities
        .contains(&PluginCapability::RenderWidgets));
    assert_eq!(plugin.max_processes, 7);

    drop(plugin);
    assert_eq!(counters.lock().unwrap().shutdowns, 1);
}

#[test]
fn ticks_cache_draws_and_keep_the_last_good_one() {
    let counters = Arc::new(Mutex::new(Counters::default()));
    let session = FakeSession::new("cache-widget", "first", counters.clone());
    let mut plugin = WasmWidgetPlugin::load_with(
        &temp_path("cache"),
        scripted_launcher(vec![Launch::Session(Box::new(session))]),
    )
    .unwrap();
    let mut host = FakeHost::new();

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(counters.lock().unwrap().renders, 1);
    assert_eq!(draw_text(&mut plugin, &mut host), "first");

    counters.lock().unwrap().fail = true;
    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "first");

    let status = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "status", "").unwrap()
    };
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert_eq!(status["ticks"], 2);
    assert_eq!(status["ops"], 1);
    assert_eq!(status["last_error"], "render failed");

    counters.lock().unwrap().fail = false;
    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    let status = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "status", "").unwrap()
    };
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert!(status["last_error"].is_null());
}

#[test]
fn reload_requests_the_new_manifest_before_switching() {
    let path = temp_path("reload");
    std::fs::write(&path, b"wasm").unwrap();
    let first = Arc::new(Mutex::new(Counters::default()));
    let second = Arc::new(Mutex::new(Counters::default()));
    let mut plugin = WasmWidgetPlugin::load_with(
        &path,
        scripted_launcher(vec![
            Launch::Session(Box::new(FakeSession::new(
                "reload-widget",
                "old",
                first.clone(),
            ))),
            Launch::Session(Box::new(FakeSession::new(
                "reload-widget",
                "new",
                second.clone(),
            ))),
        ]),
    )
    .unwrap();
    let mut host = FakeHost::new();

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "old");

    let result = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "reload", "").unwrap()
    };
    assert_eq!(result, r#"{"reload":"requested"}"#);
    assert_eq!(first.lock().unwrap().shutdowns, 1);

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "new");

    let _ = std::fs::remove_file(&path);
}

#[test]
fn reload_failure_keeps_the_previous_host() {
    let path = temp_path("reload-fail");
    std::fs::write(&path, b"wasm").unwrap();
    let counters = Arc::new(Mutex::new(Counters::default()));
    let mut plugin = WasmWidgetPlugin::load_with(
        &path,
        scripted_launcher(vec![
            Launch::Session(Box::new(FakeSession::new(
                "stable-widget",
                "stable",
                counters.clone(),
            ))),
            Launch::Fail("new host did not start".to_string()),
        ]),
    )
    .unwrap();
    let mut host = FakeHost::new();

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    let result = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "reload", "").unwrap()
    };
    assert_eq!(result, r#"{"reload":"requested"}"#);
    assert_eq!(counters.lock().unwrap().shutdowns, 0);

    let status = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "status", "").unwrap()
    };
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert!(status["last_error"]
        .as_str()
        .unwrap()
        .contains("reload failed"));

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "stable");

    let _ = std::fs::remove_file(&path);
}

#[test]
fn discover_ignores_a_missing_directory() {
    let dir = temp_path("missing-dir");
    assert!(super::discover(&dir).is_empty());
}

#[test]
fn shell_host_round_trips_manifest_render_and_shutdown() {
    if !Command::new("sh")
        .arg("-c")
        .arg("exit 0")
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
    {
        return;
    }
    let script = r#"
while IFS= read -r line; do
  case "$line" in
    *'"type":"manifest"'*)
      printf '%s\n' '{"type":"manifest","manifest":{"name":"shell-widget","version":"1.0.0","max_processes":5}}'
      ;;
    *'"type":"shutdown"'*)
      exit 0
      ;;
    *)
      printf '%s\n' '{"type":"draw","ops":[{"op":"text","rect":{"x":0,"y":0,"width":10,"height":1},"spans":[{"text":"ok"}]}]}'
      ;;
  esac
done
"#;
    let mut command = Command::new("sh");
    command.arg("-c").arg(script);
    let mut host = ProcessHost::spawn_command(command).expect("shell host must start");

    let manifest = host.manifest().expect("manifest response");
    assert_eq!(manifest.name, "shell-widget");
    assert_eq!(manifest.max_processes, 5);

    let draw = host.render(&sample_state()).expect("render response");
    assert_eq!(draw.ops.len(), 1);
    match &draw.ops[0] {
        contract::Op::Text { spans, .. } => assert_eq!(spans[0].text, "ok"),
        other => panic!("expected a text op, got {other:?}"),
    }

    host.shutdown();
    assert!(host.manifest().is_err());
}

#[test]
fn configured_host_serves_the_widget_fixture() {
    let Ok(host_bin) = std::env::var("XTOP_WASM_HOST") else {
        return;
    };
    let module =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon-widget/widget.wasm");
    let mut host = ProcessHost::spawn_program(Path::new(&host_bin), &module)
        .expect("configured host must start");
    let manifest = host.manifest().expect("fixture manifest");
    assert!(!manifest.name.trim().is_empty());
    host.render(&sample_state()).expect("fixture render");
    host.shutdown();
}
