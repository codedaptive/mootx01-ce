//! A finder package's `selector_manifest.json` as read, before `FactFinderPackage::load` checks it.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(super) struct RawFinder {
    pub(super) labels: Vec<String>,
    pub(super) label_texts: BTreeMap<String, String>,
    pub(super) variants: BTreeMap<String, Vec<String>>,
}
#[derive(Deserialize)]
pub(super) struct RawManifest {
    #[serde(deserialize_with = "fact_extraction_kit::integral_i64")]
    pub(super) schema_version: i64,
    #[serde(default = "default_span_budget", deserialize_with = "fact_extraction_kit::integral_usize")]
    pub(super) span_budget: usize,
    pub(super) architecture: String,
    #[serde(default)]
    pub(super) diagnostic_only: Option<bool>,
    pub(super) template_sha256: String,
    pub(super) template_files_sha256: BTreeMap<String, String>,
    pub(super) template_identity_format: String,
    pub(super) router_config_sha256: String,
    #[serde(default)]
    pub(super) level_map_sha256: Option<String>,
    #[serde(default)]
    pub(super) finder_loop_sha256: Option<String>,
    pub(super) finders: BTreeMap<String, RawFinder>,
}

/// The absent `span_budget` is 510 in both ports, independent of the ceiling.
fn default_span_budget() -> usize {
    510
}
