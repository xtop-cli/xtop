use xtop_addon_api::model::{NetworkDetails, RouteInfo};
use xtop_addon_api::widget as c;

pub(super) fn networks_to_contract(networks: &[NetworkDetails]) -> Vec<c::NetworkDetails> {
    networks
        .iter()
        .map(|network| c::NetworkDetails {
            name: network.name.clone(),
            mac: network.mac.clone(),
            wireless: network.wireless.as_ref().map(|wireless| c::Wireless {
                ssid: wireless.ssid.clone(),
                signal_dbm: wireless.signal_dbm,
                link_quality: wireless.link_quality,
                frequency_mhz: wireless.frequency_mhz,
            }),
        })
        .collect()
}

pub(super) fn routes_to_contract(routes: &[RouteInfo]) -> Vec<c::Route> {
    routes
        .iter()
        .map(|route| c::Route {
            destination: route.destination.clone(),
            gateway: route.gateway.clone(),
            interface: route.interface.clone(),
            metric: route.metric,
            prefix_length: route.prefix_length,
            flags: route.flags,
        })
        .collect()
}
