use super::status::*;

#[test]
fn battery_maps_charging_ac_and_discharging_states() {
    let charging = map_battery_status(1, BATTERY_FLAG_CHARGING, 67, BATTERY_UNKNOWN_TIME)
        .expect("battery present");
    assert_eq!(charging.state, "Charging");
    assert_eq!(charging.percentage, 67.0);
    assert_eq!(charging.time_to_empty, None);
    assert_eq!(charging.time_to_full, None);

    let full = map_battery_status(1, 0, 100, BATTERY_UNKNOWN_TIME).expect("full");
    assert_eq!(full.state, "Full");

    let ac = map_battery_status(1, 0, 80, BATTERY_UNKNOWN_TIME).expect("ac-attached");
    assert_eq!(ac.state, "Not charging");

    let discharging = map_battery_status(0, 0, 45, 5400).expect("discharging with known time");
    assert_eq!(discharging.state, "Discharging");
    assert_eq!(discharging.time_to_empty, Some(5400));
    assert_eq!(discharging.health, 0.0, "no health source on Windows");
}

#[test]
fn battery_absent_when_hardware_reports_none() {
    assert!(map_battery_status(255, 255, 255, BATTERY_UNKNOWN_TIME).is_none());
    assert!(map_battery_status(0, BATTERY_FLAG_NO_BATTERY, 255, BATTERY_UNKNOWN_TIME).is_none());
}
