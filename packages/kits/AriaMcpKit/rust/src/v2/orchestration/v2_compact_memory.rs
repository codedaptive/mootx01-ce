//! One compact memory row of a synthesis or federated-search result.
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2CompactMemory {
    pub memory_id: Uuid,
    pub subject: Option<String>,
    pub score: Option<f64>,
    pub provenance: Option<String>,
    pub context: Option<String>,
    pub excerpt: Option<String>,
    /// When the memory's event happened; every row the AI picks from carries
    /// it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_time: Option<String>,
}
