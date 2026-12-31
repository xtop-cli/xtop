use crate::core::config::default_alerts;
use crate::core::config::Config;
use crate::core::layout::LayoutMode;
use crate::core::state::FullScreenWidget;

use super::support::test_state;

#[test]
fn test_fullscreen_widget_cycle() {
    assert_eq!(FullScreenWidget::None.next(), FullScreenWidget::Cpu);
    assert_eq!(FullScreenWidget::Battery.next(), FullScreenWidget::None);
}

#[test]
fn test_alert_thresholds_default() {
    let a = default_alerts();
    assert_eq!(a.cpu_high, 90.0);
    assert_eq!(a.mem_high, 90.0);
    assert_eq!(a.disk_high, 90.0);
}

#[test]
fn test_config_default() {
    let c = Config::default();
    assert_eq!(c.theme, "x");
    assert_eq!(c.layout_mode, LayoutMode::Dashboard);
    assert_eq!(c.update_interval_ms, 1000);
}

#[test]
fn test_snapshot_cache_empty_before_first_tick() {
    let state = test_state(vec![]);
    assert!(state.snapshot_cache().is_none());
}
