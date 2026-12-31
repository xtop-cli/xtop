use xtop_addon_api::model::BatteryInfo;

const ACLINE_ONLINE: u8 = 1;
pub(super) const BATTERY_FLAG_CHARGING: u8 = 0x08;
pub(super) const BATTERY_FLAG_NO_BATTERY: u8 = 0x80;
const BATTERY_UNKNOWN_PERCENT: u8 = 255;
pub(super) const BATTERY_UNKNOWN_TIME: u32 = u32::MAX;

/// Battery state label and times from raw `SYSTEM_POWER_STATUS` fields.
///
/// Pure so the mapping is unit-tested with fixtures. `time_to_full` is
/// never reported by the API and `health`/`cycle_count` have no source, so
/// they stay default/`None` (widgets hide them, never fabricated).
pub(super) fn map_battery_status(
    ac_line: u8,
    flag: u8,
    percent: u8,
    life_time: u32,
) -> Option<BatteryInfo> {
    if flag & BATTERY_FLAG_NO_BATTERY != 0 || percent == BATTERY_UNKNOWN_PERCENT {
        return None;
    }
    let state = if flag & BATTERY_FLAG_CHARGING != 0 {
        "Charging"
    } else if ac_line == ACLINE_ONLINE && percent == 100 {
        "Full"
    } else if ac_line == ACLINE_ONLINE {
        "Not charging"
    } else {
        "Discharging"
    };
    let time_to_empty = if state == "Discharging" && life_time != BATTERY_UNKNOWN_TIME {
        Some(life_time as u64)
    } else {
        None
    };
    Some(BatteryInfo {
        name: "Battery".to_string(),
        percentage: percent as f32,
        state: state.to_string(),
        time_to_full: None,
        time_to_empty,
        health: 0.0,
        cycle_count: None,
    })
}
