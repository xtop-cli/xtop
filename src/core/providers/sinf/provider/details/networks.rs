use std::cell::RefCell;
use std::time::Instant;

use sinf::network::{Networks, WirelessInfo as SinfWireless};
use xtop_addon_api::model::{NetworkDetails, RouteInfo, WirelessInfo};

use crate::core::providers::sinf::platform;

/// Collect the system routes (sinf caches on Windows until the next refresh).
pub(crate) fn collect_routes(networks: &Networks) -> Vec<RouteInfo> {
    networks
        .routes_cached()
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

/// Collect the configured DNS servers (sinf caches on Windows until refresh).
pub(crate) fn collect_dns_servers(networks: &Networks) -> Vec<String> {
    networks
        .dns_servers_cached()
        .into_iter()
        .map(|server| server.to_string())
        .collect()
}

type CachedMeta = (Instant, Vec<RouteInfo>, Vec<String>);

/// Snapshot routes and DNS servers with the platform TTL.
///
/// Windows caches them because its DNS query costs milliseconds; every other
/// platform has a zero TTL and collects both fresh on each snapshot.
#[derive(Default)]
pub(crate) struct NetworkMetaCache {
    cached: RefCell<Option<CachedMeta>>,
}

impl NetworkMetaCache {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn collect(&self, networks: &Networks) -> (Vec<RouteInfo>, Vec<String>) {
        let ttl = platform::network_meta_ttl();
        if !ttl.is_zero() {
            let fresh = self.cached.borrow().as_ref().and_then(|(at, routes, dns)| {
                (at.elapsed() < ttl).then(|| (routes.clone(), dns.clone()))
            });
            if let Some(value) = fresh {
                return value;
            }
        }
        let routes = collect_routes(networks);
        let dns = collect_dns_servers(networks);
        if !ttl.is_zero() {
            *self.cached.borrow_mut() = Some((Instant::now(), routes.clone(), dns.clone()));
        }
        (routes, dns)
    }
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
