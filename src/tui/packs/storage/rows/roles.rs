//! Disk meter role and available-share selection.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{ROLE_ALERT, ROLE_GOOD, ROLE_WARN};
use xtop_addon_api::model::DiskInfo;

pub(super) struct DiskRoles {
    pub role: usize,
    pub avail_pct: f64,
    pub avail_role: usize,
}

pub(super) fn disk_roles(state: &dyn WidgetState, disk: &DiskInfo) -> DiskRoles {
    let pct = disk.percent;
    let role = if pct >= state.alerts().disk_high {
        ROLE_ALERT
    } else if pct >= 50.0 {
        ROLE_WARN
    } else {
        ROLE_GOOD
    };
    let avail_pct = if disk.total_space == 0 {
        0.0
    } else {
        disk.available_space as f64 / disk.total_space as f64 * 100.0
    };
    // Avail mirrors the used ramp inverted (used past the threshold reads
    // alert: little headroom left).
    let avail_role = if 100.0 - avail_pct >= state.alerts().disk_high {
        ROLE_ALERT
    } else if avail_pct <= 50.0 {
        ROLE_WARN
    } else {
        ROLE_GOOD
    };
    DiskRoles {
        role,
        avail_pct,
        avail_role,
    }
}
