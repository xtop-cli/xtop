use xtop_addon_api::model::SystemInfo;
use xtop_addon_api::widget as c;

pub(super) fn system_info_to_contract(sys_info: &SystemInfo) -> c::SinfInfo {
    c::SinfInfo {
        hostname: sys_info.hostname.clone(),
        os_version: sys_info.os_version.clone(),
        kernel: sys_info.kernel.clone(),
        desktop_env: sys_info.desktop_env.clone(),
        shell: sys_info.shell.clone(),
        cpu_model: sys_info.cpu_model.clone(),
        package_power_w: sys_info.package_power_w,
    }
}
