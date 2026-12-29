// feature_extractors/system_telemetry_sample.rs
//
// `SystemTelemetrySample`.

// MARK: - SystemTelemetry

#[derive(Debug, Clone, Copy)]
pub struct SystemTelemetrySample {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub disk_free_bytes: u64,
    pub network_up_bytes: u64,
    pub network_down_bytes: u64,
    pub battery_level: f32,
    pub thermal_state: i32,
    pub capture_time: f64,
}
