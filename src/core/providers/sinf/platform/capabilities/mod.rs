//! Platform capability probes the shared sinf provider consults before
//! trusting or collecting values a backend may leave as placeholders.
//!
//! Windows `sinf` reports every process as `Run`, returns a zero start time
//! for processes it cannot open, has no load average, exposes no GPU
//! temperature, and walks the whole system handle table per process for
//! open-file lists. The `windows` and `other` modules expose the same
//! surface; `other` keeps the historical unix behavior unchanged.

#[cfg(not(target_os = "windows"))]
mod other;
#[cfg(not(target_os = "windows"))]
mod other_cadence;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod windows_cadence;

#[cfg(not(target_os = "windows"))]
pub use other::{
    cpu_warmup_settle, gpu_refresh_by_default, gpu_temperature, gpu_usage, load_average,
    open_files_supported, process_state_supported, run_time, thread_count,
};
#[cfg(not(target_os = "windows"))]
pub use other_cadence::{
    components_interval, cpu_details_interval, network_meta_ttl, tasks_refresh_needed,
};
#[cfg(target_os = "windows")]
pub use windows::{
    cpu_warmup_settle, gpu_refresh_by_default, gpu_temperature, gpu_usage, load_average,
    open_files_supported, process_state_supported, run_time, thread_count,
};
#[cfg(target_os = "windows")]
pub use windows_cadence::{
    components_interval, cpu_details_interval, network_meta_ttl, tasks_refresh_needed,
};
