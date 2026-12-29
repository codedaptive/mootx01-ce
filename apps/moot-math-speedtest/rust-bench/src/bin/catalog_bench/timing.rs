use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Timing {
    pub(crate) warmup_ms: u64,
    pub(crate) measure_ms: u64,
    pub(crate) quick_mode: bool,
}
