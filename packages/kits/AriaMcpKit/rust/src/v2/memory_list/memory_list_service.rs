//! `MemoryListService`: the typed memory list service over a snapshot provider.

use uuid::Uuid;

use super::MemoryListCursorStore;

pub struct MemoryListService<P> {
    pub(super) provider: P,
    pub(super) cursors: std::sync::Arc<MemoryListCursorStore>,
    pub(super) default_estate_id: Uuid,
}
