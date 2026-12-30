//! Shared helpers and sample state for the adapter tests.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::super::contract;
use super::super::host::WasmWidgetPlugin;
use super::fake_host::FakeHost;
use crate::core::plugins::runtime::{Plugin, PluginCapability, PluginContext};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

pub(super) fn temp_path(label: &str) -> PathBuf {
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

pub(super) fn context<'a>(host: &'a mut FakeHost) -> PluginContext<'a> {
    PluginContext::new(
        host,
        PathBuf::from("/tmp/xtop-wasm-test"),
        vec![PluginCapability::ReadSystemInfo],
    )
}

pub(super) fn draw_text(plugin: &mut WasmWidgetPlugin, host: &mut FakeHost) -> String {
    let mut ctx = context(host);
    let json = plugin.execute(&mut ctx, "render", "").unwrap();
    let list: contract::DrawList = serde_json::from_str(&json).unwrap();
    match &list.ops[0] {
        contract::Op::Text { spans, .. } => spans[0].text.clone(),
        other => panic!("expected a text op, got {other:?}"),
    }
}
