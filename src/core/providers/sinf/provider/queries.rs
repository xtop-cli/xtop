//! On-demand system and network queries.

use super::SinfProvider;

impl SinfProvider {
    pub fn hardware_inventory(&self) -> Result<sinf::hardware::Hardware, sinf::Error> {
        sinf::hardware::Hardware::new()
    }

    pub fn routes(&self) -> Vec<sinf::network::Route> {
        self.networks.routes_cached()
    }

    pub fn dns_servers(&self) -> Vec<std::net::IpAddr> {
        self.networks.dns_servers_cached()
    }

    pub fn connections(&self) -> Vec<sinf::network::Connection> {
        self.networks.connections()
    }
}
