//! `GraphFoldPayload`: one fold of `GraphPayload`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphFoldPayload {
    #[serde(rename = "stableKey")]
    pub stable_key: String,
    #[serde(rename = "communityKey")]
    pub community_key: String,
    pub code: Option<String>,
    pub label: Option<String>,
    pub size: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    #[serde(rename = "representativeIds")]
    pub representative_ids: Vec<String>,
}
