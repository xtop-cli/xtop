//! Native widget pack: Rust renderers compiled into the kernel.
//!
//! The pack keeps the historical widget names layouts use (`header`, `cpu`,
//! `memory`, `storage`, `network`, `processes`, `summary`, `disk_io` and
//! `sensors`) available without APIs, WASM or external dependencies. Runtime
//! widgets and plugins keep precedence over these renderers.

pub(crate) mod cpu;
pub(crate) mod disk_io;
pub(crate) mod header;
pub(crate) mod memory;
pub(crate) mod network;
pub(crate) mod processes;
pub(crate) mod sensors;
pub(crate) mod shared;
pub(crate) mod storage;
pub(crate) mod summary;

#[cfg(test)]
pub(crate) mod testkit;

use std::collections::HashMap;
use std::sync::Arc;

use crate::core::render::WidgetRenderer;

/// Renderers keyed by the widget names layouts reference.
pub(crate) fn registry() -> HashMap<&'static str, WidgetRenderer> {
    let mut renderers: HashMap<&'static str, WidgetRenderer> = HashMap::new();
    renderers.insert("header", Arc::new(header::render));
    renderers.insert("cpu", Arc::new(cpu::render));
    renderers.insert("memory", Arc::new(memory::render));
    renderers.insert("storage", Arc::new(storage::render));
    renderers.insert("network", Arc::new(network::render));
    renderers.insert("processes", Arc::new(processes::render));
    renderers.insert("summary", Arc::new(summary::render));
    renderers.insert("disk_io", Arc::new(disk_io::render));
    renderers.insert("sensors", Arc::new(sensors::render));
    renderers
}
