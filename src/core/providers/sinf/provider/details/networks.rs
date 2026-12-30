use sinf::network::{Networks, WirelessInfo as SinfWireless};
use xtop_addon_api::model::{NetworkDetails, RouteInfo, WirelessInfo};

/// Collect the system routes.
pub(crate) fn collect_routes(networks: &Networks) -> Vec<RouteInfo> {
    networks
        .routes()
        .into_iter()
        .map(|route| RouteInfo {
            destination: route.destination.to_string(),
            gateway: route.gateway.to_string(),
            interface: route.interface,
            metric: route.metric,
            prefix_length: route.prefix_length,
            flags: route.flags,
        })
        .collect()
}

/// Collect the configured DNS servers.
pub(crate) fn collect_dns_servers(networks: &Networks) -> Vec<String> {
    networks
        .dns_servers()
        .into_iter()
        .map(|server| server.to_string())
        .collect()
}

fn map_wireless(wireless: &SinfWireless) -> WirelessInfo {
    WirelessInfo {
        ssid: wireless.ssid.clone(),
        signal_dbm: wireless.signal_dbm,
        link_quality: wireless.link_quality,
        frequency_mhz: wireless.frequency_mhz,
    }
}

/// Collect the per-interface extended network details.
pub(crate) fn collect_network_details(networks: &Networks) -> Vec<NetworkDetails> {
    networks
        .iter()
        .map(|(name, data)| NetworkDetails {
            name: name.to_string_lossy().to_string(),
            mac: data.mac_address().to_string(),
            wireless: data.wireless().map(|wireless| map_wireless(&wireless)),
            operational_state: format!("{:?}", data.operational_state()),
            carrier: data.carrier(),
            duplex: data.duplex().map(|duplex| format!("{duplex:?}")),
            carrier_changes: data.carrier_changes(),
        })
        .collect()
}
