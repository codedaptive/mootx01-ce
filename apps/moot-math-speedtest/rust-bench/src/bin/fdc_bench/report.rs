use serde::Serialize;

use super::measurement::Measurement;
use super::timing::Timing;

#[derive(Serialize)]
pub(crate) struct Report {
    pub(crate) schema_version: &'static str,
    pub(crate) language: &'static str,
    pub(crate) op: &'static str,
    pub(crate) date: String,
    pub(crate) generated_at: String,
    pub(crate) hardware_tag: String,
    pub(crate) commit_sha: String,
    pub(crate) classifier_version: String,
    pub(crate) data_version: String,
    pub(crate) semantic_model_version: String,
    pub(crate) semantic_model_sha256: String,
    pub(crate) cold_start_ns: u128,
    pub(crate) timing: Timing,
    pub(crate) quick_mode: bool,
    pub(crate) measurements: Vec<Measurement>,
}
