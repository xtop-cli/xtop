use sinf::system::{CpuRefreshKind, RefreshKind, System};
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::super::system_info::initial_system_info;

/// Host identity and CPU model without process/disk/provider startup.
pub(crate) fn host() -> Result<(SystemSnapshot, SystemInfo), String> {
    let sys =
        System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()))
            .map_err(|error| error.to_string())?;
    let details = sys.cpu_details();
    Ok((
        SystemSnapshot::default(),
        initial_system_info(&sys, &details),
    ))
}
