//! `MemoryListRequest`: the decoded arguments of `moot_memory_list`.

use uuid::Uuid;

use super::MemoryListFilter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryListRequest {
    pub estate_id: Option<Uuid>,
    pub wing: String,
    pub room: Option<String>,
    pub filter: Option<MemoryListFilter>,
    pub limit: usize,
    pub cursor: Option<String>,
}
