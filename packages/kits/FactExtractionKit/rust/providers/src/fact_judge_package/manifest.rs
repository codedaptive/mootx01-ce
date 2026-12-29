use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(super) struct Manifest {
    pub(super) schema_version: i64,
    pub(super) architecture: String,
    pub(super) prompt_format: String,
    pub(super) template_sha256: String,
    pub(super) files_sha256: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) runtime: Option<String>,
    #[serde(default)]
    pub(super) files: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub(super) max_tokens: Option<i64>,
    #[serde(default)]
    pub(super) scores_columns: Option<Value>,
    #[serde(default)]
    pub(super) labels: Option<Value>,
    #[serde(default)]
    pub(super) support_index: Option<Value>,
    #[serde(default)]
    pub(super) rungs: Option<Value>,
    #[serde(default)]
    pub(super) asset_sha256: Option<Value>,
}
