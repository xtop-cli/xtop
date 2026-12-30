//! Tests for the plugin host: lifecycle, enable/disable toggling and
//! metadata. Kept out of `manager.rs` to keep the production file small.

use super::*;
use crate::core::plugins::runtime::{AlertThresholds, PluginManifest, RuntimeConfig};
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

#[derive(Debug)]
struct TestPlugin;

impl Plugin for TestPlugin {
    fn manifest(&self) -> PluginManifest {
        PluginManifest {
            id: "test".into(),
            name: "Test".into(),
            version: "0.1.0".into(),
            description: "test plugin".into(),
            capabilities: Vec::new(),
        }
    }
}

struct TestHost {
    alerts: AlertThresholds,
}

impl TestHost {
    fn new() -> Self {
        Self {
            alerts: AlertThresholds {
                cpu_high: 90.0,
                mem_high: 90.0,
                disk_high: 90.0,
            },
        }
    }
}

impl HostState for TestHost {
    fn snapshot(&self) -> SystemSnapshot {
        SystemSnapshot::default()
    }
    fn system_info(&self) -> SystemInfo {
        SystemInfo::default()
    }
    fn kill_process(&mut self, _pid: u32) -> bool {
        false
    }
    fn set_alert_thresholds(&mut self, cpu: f64, mem: f64, disk: f64) {
        self.alerts = AlertThresholds {
            cpu_high: cpu,
            mem_high: mem,
            disk_high: disk,
        };
    }
    fn alerts(&self) -> AlertThresholds {
        self.alerts.clone()
    }
    fn config(&self) -> RuntimeConfig {
        RuntimeConfig {
            theme: "x".into(),
            layout: "dashboard".into(),
            interval_ms: 1000,
            hostname: "test".into(),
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

#[test]
fn plugins_can_be_disabled_and_enabled_again() {
    let dir = std::env::temp_dir().join(format!("xtop-plugin-toggle-{}", std::process::id()));
    let mut host = TestHost::new();
    let mut manager = PluginManager::new(dir.clone());
    manager
        .register(Box::new(TestPlugin), &mut host)
        .expect("register plugin");
    assert!(manager.is_enabled("test").unwrap());
    assert_eq!(manager.plugin_infos()[0].name, "Test");

    assert!(manager.set_enabled("test", false, &mut host).unwrap());
    assert!(!manager.is_enabled("test").unwrap());
    assert!(!manager.plugin_infos()[0].enabled);

    assert!(manager.set_enabled("test", true, &mut host).unwrap());
    assert!(manager.is_enabled("test").unwrap());
    let _ = std::fs::remove_dir_all(dir);
}
