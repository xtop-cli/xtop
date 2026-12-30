use crate::core::plugins::runtime::SystemDataProvider;
use xtop_addon_api::model::{BatteryInfo, SystemSnapshot};

use super::CompositeProvider;

struct Mock {
    batteries: Vec<BatteryInfo>,
}

impl SystemDataProvider for Mock {
    fn refresh_all(&mut self) {}
    fn snapshot(&self) -> SystemSnapshot {
        SystemSnapshot::default()
    }
    fn batteries(&self) -> Vec<BatteryInfo> {
        self.batteries.clone()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[test]
fn snapshot_overlays_extra_provider_fields() {
    let primary = Mock {
        batteries: Vec::new(),
    };
    let extra = Mock {
        batteries: vec![BatteryInfo {
            name: "BAT0".into(),
            percentage: 80.0,
            state: "Discharging".into(),
            time_to_full: None,
            time_to_empty: Some(60),
            health: 95.0,
            cycle_count: None,
        }],
    };
    let mut composite = CompositeProvider::new(Box::new(primary));
    composite.add_extras(vec![Box::new(extra)]);
    assert_eq!(composite.snapshot().batteries.len(), 1);
}
