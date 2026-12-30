//! Wireless SSID and signal details for one interface.

use crate::core::pack::WidgetState;

pub(super) fn wireless_text(state: &dyn WidgetState, name: &str) -> String {
    state
        .snapshot()
        .and_then(|snapshot| {
            snapshot
                .details
                .networks
                .iter()
                .find(|details| details.name == name)
        })
        .and_then(|details| details.wireless.as_ref())
        .map(|wireless| {
            let ssid = wireless.ssid.as_deref().unwrap_or("?");
            match wireless.signal_dbm {
                Some(signal) => format!("{ssid} {signal}dBm"),
                None => ssid.to_string(),
            }
        })
        .unwrap_or_default()
}
