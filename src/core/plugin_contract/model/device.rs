//! Device data: batteries and GPUs.

#[derive(Debug, Clone)]
pub struct BatteryInfo {
    pub name: String,
    pub percentage: f32,
    pub state: String,
    pub time_to_full: Option<u64>,
    pub time_to_empty: Option<u64>,
    pub health: f32,
    pub cycle_count: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct GpuInfo {
    pub name: String,
    pub usage: f64,
    pub temperature: f32,
    pub memory_total: u64,
    pub memory_used: u64,
}
