use serde::Serialize;
use uuid::Uuid;

use super::serialize_uuid::serialize_uuid;
use super::v2_fetch_reference::V2FetchReference;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2CompactMemory {
    #[serde(serialize_with = "serialize_uuid")]
    pub memory_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")] pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")] pub provenance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub excerpt: Option<String>,
    /// When the memory's event happened; every row the AI picks from carries
    /// it.
    #[serde(skip_serializing_if = "Option::is_none")] pub event_time: Option<String>,
    pub fetch: V2FetchReference,
}
