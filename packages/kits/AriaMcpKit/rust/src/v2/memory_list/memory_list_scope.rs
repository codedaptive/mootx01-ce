//! `MemoryListScope`: the estate, placement and filter a listing and its
//! cursors are bound to.

use uuid::Uuid;

use super::MemoryListFilter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MemoryListScope {
    pub(super) estate_id: Uuid,
    pub(super) wing: String,
    pub(super) room: Option<String>,
    pub(super) filter: Option<MemoryListFilter>,
}
