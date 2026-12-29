//! `GraphBridgePayload`: one bridge of `GraphPayload` and `StoredGraphPayload`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphBridgePayload {
    pub level: String,
    #[serde(rename = "sourceKey")]
    pub source_key: String,
    #[serde(rename = "targetKey")]
    pub target_key: String,
    #[serde(rename = "edgeType")]
    pub edge_type: String,
    pub weight: f64,
    #[serde(rename = "edgeCount")]
    pub edge_count: i64,
}
