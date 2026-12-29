use serde::Serialize;

use super::measurement::Measurement;
use super::platform::Platform;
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
    pub(crate) vector_root: String,
    pub(crate) timing: Timing,
    pub(crate) platform: Platform,
    pub(crate) measurements: Vec<Measurement>,
}
