use crate::core::plugin_contract::model::PressureSample;
use sinf::system::Pressure;

/// Processes (sorted by CPU, descending) that get scalar extended details.
pub(crate) const MAX_DETAILED_PROCESSES: usize = 50;
/// Processes (sorted by CPU, descending) that get per-process TCP accounting.
pub(crate) const MAX_DETAILED_NET_PROCESSES: usize = 3;
/// Processes that get the open-file list resolved.
pub(crate) const MAX_DETAILED_OPEN_FILE_PROCESSES: usize = 10;
/// Descriptors kept per process for the open-file list.
pub(crate) const MAX_OPEN_FILES_PER_PROCESS: usize = 32;

pub(super) fn pressure_sample(pressure: Pressure) -> PressureSample {
    PressureSample {
        avg10: pressure.avg10,
        avg60: pressure.avg60,
        avg300: pressure.avg300,
    }
}

pub(super) fn optional_pressure(pressure: Option<Pressure>) -> Option<PressureSample> {
    pressure.map(pressure_sample)
}
