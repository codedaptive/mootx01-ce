use super::ArcticHead;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize)]
pub(crate) struct StandaloneHeader {
    pub(crate) schema_version: u32,
    pub(crate) architecture: String,
    pub(crate) template_sha256: String,
    pub(crate) heads: BTreeMap<String, ArcticHead>,
    #[serde(default)]
    pub(crate) threshold: Option<f64>,
    #[serde(default)]
    pub(crate) top_k: Option<usize>,
}
