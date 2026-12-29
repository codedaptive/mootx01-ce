use serde::{Deserialize, Serialize};
use crate::ModelLoadStatus;
use super::ModelBenchStackSample;

/// One bench run of one model; its JSON keys are camelCase.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelBenchReport {
    /// The model's id, package id or name.
    pub model: String,
    /// `encoder`, `pair`, `classifier` or `nuextract`.
    pub kind: String,
    /// Distinct inputs.
    pub inputs: usize,
    /// Passes over the inputs after the first call.
    pub repeats: usize,
    /// Seconds of the first call. That call includes the model's lazy load and, for an
    /// encoder or pair scorer, its first input; absent when it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_seconds: Option<f64>,
    /// Items timed after the first call: `inputs × repeats`, or more when the
    /// run must last `minimum_seconds` (failures included).
    pub items: usize,
    /// Milliseconds per item, the median (nearest rank) of the items that succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ms_per_item_median: Option<f64>,
    /// Milliseconds per item, the 95th percentile (nearest rank).
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "msPerItemP95")]
    pub ms_per_item_p95: Option<f64>,
    /// Items (and a failed first call) that failed.
    pub failures: usize,
    /// The first failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_failure: Option<String>,
    /// The host's load states after the run.
    pub load_state: Vec<ModelLoadStatus>,
    /// The process's peak resident memory, in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_resident_bytes: Option<i64>,
    /// The stack sample taken while the items ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_sample: Option<ModelBenchStackSample>,
    /// The second process holding the Neural Engine during the run (`--stress`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stress_process: Option<u32>,
}
