#[derive(Debug, Clone)]
pub(crate) struct Measurement {
    pub(crate) algorithm: &'static str,
    pub(crate) params: String,
    pub(crate) iterations: u64,
    pub(crate) ns_per_call_min: u128,
    pub(crate) ns_per_call_mean: u128,
    pub(crate) ns_per_call_stddev: u128,
}
