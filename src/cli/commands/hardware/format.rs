//! Shared value formatting for hardware output.

pub(super) fn sensor_unit(kind: sinf::hardware::SensorKind) -> &'static str {
    match kind {
        sinf::hardware::SensorKind::Temperature => " C",
        sinf::hardware::SensorKind::Fan => " rpm",
        sinf::hardware::SensorKind::Voltage => " V",
        sinf::hardware::SensorKind::Current => " A",
        sinf::hardware::SensorKind::Power => " W",
        sinf::hardware::SensorKind::Humidity => " %",
        sinf::hardware::SensorKind::Pwm => "",
        sinf::hardware::SensorKind::Energy => " J",
        sinf::hardware::SensorKind::Other => "",
    }
}

pub(super) fn option(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("-")
}

pub(super) fn something_or<T: std::fmt::Display>(value: Option<T>, fallback: &str) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| fallback.to_string())
}
