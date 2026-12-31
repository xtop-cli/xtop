use xtop_addon_api::model::NetworkInfo;
use xtop_addon_api::widget as c;

pub(super) fn networks_to_contract(networks: &[NetworkInfo]) -> Vec<c::Network> {
    networks
        .iter()
        .map(|net| c::Network {
            name: net.name.clone(),
            received: net.received,
            transmitted: net.transmitted,
            rx_speed: net.rx_speed,
            tx_speed: net.tx_speed,
            ip: net.ip.clone(),
        })
        .collect()
}
