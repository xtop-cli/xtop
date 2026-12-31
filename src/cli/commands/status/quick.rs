//! Section-scoped sampling for `xtop status <section>`.

use crate::cli::commands::monitor;
use crate::core::providers::sinf::quick as sinf_quick;
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::section::StatusSection;

pub(super) fn sample(section: StatusSection) -> anyhow::Result<(SystemSnapshot, SystemInfo)> {
    let result = match section {
        StatusSection::Summary => return monitor::sample(),
        StatusSection::Host => sinf_quick::host(),
        StatusSection::Cpu => sinf_quick::cpu(),
        StatusSection::Memory | StatusSection::Swap => sinf_quick::memory(),
        StatusSection::Load | StatusSection::Uptime => sinf_quick::load_uptime(),
        StatusSection::Disks => sinf_quick::disks(),
        StatusSection::DiskIo => sinf_quick::disk_io(),
        StatusSection::Network => sinf_quick::network(),
        StatusSection::Battery => sinf_quick::battery(),
        StatusSection::Gpu => sinf_quick::gpu(),
        StatusSection::Routes | StatusSection::Dns => sinf_quick::routes_dns(),
    };
    result.map_err(anyhow::Error::msg)
}
