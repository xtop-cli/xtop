//! Network snapshot mapping.

use super::super::SinfProvider;
use crate::core::plugin_contract::model::NetworkInfo;

pub(super) fn networks(provider: &SinfProvider) -> Vec<NetworkInfo> {
    provider
        .networks
        .iter()
        .map(|(name, data)| {
            let name = name.to_string_lossy().to_string();
            NetworkInfo {
                received: data.total_received(),
                transmitted: data.total_transmitted(),
                rx_speed: provider.net_rx_speed.get(&name).copied().unwrap_or(0.0),
                tx_speed: provider.net_tx_speed.get(&name).copied().unwrap_or(0.0),
                ip: data
                    .ip_networks()
                    .iter()
                    .map(|network| network.to_string())
                    .collect(),
                name,
            }
        })
        .collect()
}
