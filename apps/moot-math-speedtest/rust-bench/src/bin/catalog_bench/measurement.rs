use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Measurement {
    pub(crate) primitive: String,
    pub(crate) cookbook_section: String,
    pub(crate) cases_per_iteration: usize,
    pub(crate) iterations: usize,
    pub(crate) ns_per_batch_min: u128,
    pub(crate) ns_per_batch_mean: u128,
    pub(crate) ns_per_batch_stddev: u128,
    pub(crate) ns_per_case_min: f64,
}
