//! Network snapshot mapping.

use std::collections::HashMap;

use sinf::network::Networks;
use xtop_addon_api::model::NetworkInfo;

use super::super::SinfProvider;

pub(crate) fn map_networks(
    networks: &Networks,
    rx_speed: &HashMap<String, f64>,
    tx_speed: &HashMap<String, f64>,
) -> Vec<NetworkInfo> {
    networks
        .iter()
        .map(|(name, data)| {
            let name = name.to_string_lossy().to_string();
            NetworkInfo {
                received: data.total_received(),
                transmitted: data.total_transmitted(),
                rx_speed: rx_speed.get(&name).copied().unwrap_or(0.0),
                tx_speed: tx_speed.get(&name).copied().unwrap_or(0.0),
                ip: data
                    .ip_networks()
                    .iter()
                    .map(|network| network.to_string())
                    .collect(),
                rx_packets: data.total_packets_received(),
                tx_packets: data.total_packets_transmitted(),
                rx_errors: data.total_errors_on_received(),
                tx_errors: data.total_errors_on_transmitted(),
                rx_dropped: data.rx_dropped(),
                tx_dropped: data.tx_dropped(),
                multicast_rx: data.rx_multicast(),
                multicast_tx: data.tx_multicast(),
                collisions: data.collisions(),
                mtu: data.mtu(),
                link_speed_bps: data
                    .transmit_link_speed()
                    .or_else(|| data.receive_link_speed()),
                name,
            }
        })
        .collect()
}

pub(super) fn networks(provider: &SinfProvider) -> Vec<NetworkInfo> {
    map_networks(
        &provider.networks,
        &provider.net_rx_speed,
        &provider.net_tx_speed,
    )
}
