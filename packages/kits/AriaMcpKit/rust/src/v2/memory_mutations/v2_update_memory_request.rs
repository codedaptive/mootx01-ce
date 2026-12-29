//! `V2UpdateMemoryRequest`: the decoded arguments of `moot_update_memory`.

use uuid::Uuid;

use super::V2UpdateMutation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2UpdateMemoryRequest {
    pub memory_id: Uuid,
    pub mutation: V2UpdateMutation,
    pub note: Option<String>,
    pub estate_id: Option<Uuid>,
}
