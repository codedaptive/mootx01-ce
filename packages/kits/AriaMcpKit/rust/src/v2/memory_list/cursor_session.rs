//! `CursorSession`: the continuation state one memory list cursor names.

use uuid::Uuid;

use super::memory_list_scope::MemoryListScope;
use super::MemoryListAuthorization;

#[derive(Debug, Clone)]
pub(super) struct CursorSession {
    pub(super) authorization: MemoryListAuthorization,
    pub(super) scope: MemoryListScope,
    pub(super) revision: String,
    pub(super) last_memory_id: Uuid,
    pub(super) created_at: i64,
    pub(super) last_used_at: i64,
}
