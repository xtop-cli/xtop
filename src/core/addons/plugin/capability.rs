use crate::core::plugins::runtime::PluginCapability;

pub(super) fn map_capability(value: &str) -> PluginCapability {
    match value {
        "ReadSystemInfo" => PluginCapability::ReadSystemInfo,
        "KillProcesses" => PluginCapability::KillProcesses,
        "ModifyConfig" => PluginCapability::ModifyConfig,
        "RenderWidgets" => PluginCapability::RenderWidgets,
        other => PluginCapability::Custom(other.to_string()),
    }
}
