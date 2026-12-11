//! Initial SystemInfo capture.

use super::super::platform::shared::{desktop_env, shell};
use crate::core::plugin_contract::model::SystemInfo;
use sinf::system::{CpuDetails, System};

pub(super) fn initial_system_info(sys: &System, cpu_details: &CpuDetails) -> SystemInfo {
    SystemInfo {
        hostname: System::host_name().unwrap_or_default(),
        os_version: System::long_os_version().unwrap_or_default(),
        kernel: System::kernel_version().unwrap_or_default(),
        desktop_env: desktop_env(),
        shell: shell(),
        cpu_model: sys.cpus().first().and_then(|cpu| {
            let brand = cpu.brand().trim().to_string();
            (!brand.is_empty()).then_some(brand)
        }),
        package_power_w: cpu_details.power_watts.map(f64::from),
    }
}
