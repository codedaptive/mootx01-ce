use uuid::Uuid;

use super::v2_memory_depth::V2MemoryDepth;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MemoryGetRequest {
    pub estate_id: Option<Uuid>,
    pub memory_ids: Vec<Uuid>,
    pub depth: V2MemoryDepth,
}
