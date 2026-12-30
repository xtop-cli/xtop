//! Network interfaces and routes JSON sections.

use crate::cli::format::finite;
use serde_json::{json, Value};
use xtop_addon_api::model::SystemSnapshot;

pub(super) fn networks_value(snapshot: &SystemSnapshot) -> Vec<Value> {
    snapshot
        .networks
        .iter()
        .map(|net| {
            let details = snapshot
                .details
                .networks
                .iter()
                .find(|details| details.name == net.name);
            json!({
                "name": net.name,
                "received_bytes": net.received,
                "transmitted_bytes": net.transmitted,
                "rx_bytes_per_second": finite(net.rx_speed),
                "tx_bytes_per_second": finite(net.tx_speed),
                "ip": net.ip,
                "mac": details.map(|details| details.mac.clone()),
                "wireless": details.and_then(|details| details.wireless.as_ref()).map(|wireless| json!({
                    "ssid": wireless.ssid,
                    "signal_dbm": wireless.signal_dbm,
                    "link_quality": wireless.link_quality,
                    "frequency_mhz": wireless.frequency_mhz,
                })),
            })
        })
        .collect()
}

pub(super) fn routes_value(snapshot: &SystemSnapshot) -> Vec<Value> {
    snapshot
        .details
        .routes
        .iter()
        .map(|route| {
            json!({
                "destination": route.destination,
                "gateway": route.gateway,
                "interface": route.interface,
                "metric": route.metric,
                "prefix_length": route.prefix_length,
                "flags": route.flags,
            })
        })
        .collect()
}
