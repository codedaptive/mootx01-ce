use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Measurement {
    pub(crate) operation: String,
    pub(crate) workload: String,
    pub(crate) bytes: usize,
    pub(crate) tokens: usize,
    pub(crate) iterations: usize,
    pub(crate) ns_per_call_min: u128,
    pub(crate) ns_per_call_mean: u128,
    pub(crate) ns_per_call_stddev: u128,
}
