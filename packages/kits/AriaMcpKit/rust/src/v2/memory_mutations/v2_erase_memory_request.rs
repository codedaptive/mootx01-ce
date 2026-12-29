//! `V2EraseMemoryRequest`: the decoded arguments of `moot_erase_memory`.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2EraseMemoryRequest {
    pub memory_id: Uuid,
    pub confirmation: bool,
    pub reason: Option<String>,
    pub estate_id: Option<Uuid>,
}
