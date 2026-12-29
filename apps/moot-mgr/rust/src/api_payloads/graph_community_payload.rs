//! `GraphCommunityPayload`: one community legend entry of `GraphPayload`.

use serde::{Deserialize, Serialize};

/// One community legend entry on the wire (nested in GraphPayload). `code` and
/// `label` are always present (explicit null). `code` is the community's dominant
/// UDC/FDC classification code — a client may derive the community color from its digits
/// (hundreds → hue, tens → shade, ones → brightness). Populated by the
/// stored-snapshot enrichment (`MootManager::enrich_communities`); the count-only
/// local fallback emits explicit nulls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphCommunityPayload {
    pub id: i64,
    pub code: Option<String>,
    pub label: Option<String>,
    pub size: i64,
    #[serde(rename = "stableKey", skip_serializing_if = "Option::is_none", default)]
    pub stable_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub z: Option<f64>,
    #[serde(rename = "foldCount", skip_serializing_if = "Option::is_none", default)]
    pub fold_count: Option<i64>,
    #[serde(rename = "representativeIds", skip_serializing_if = "Option::is_none", default)]
    pub representative_ids: Option<Vec<String>>,
    #[serde(rename = "classificationPurity", skip_serializing_if = "Option::is_none", default)]
    pub classification_purity: Option<f64>,
}
