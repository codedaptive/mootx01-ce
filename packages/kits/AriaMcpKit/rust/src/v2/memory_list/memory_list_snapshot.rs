//! `MemoryListSnapshot`: the complete authorized inventory a provider captured.

use uuid::Uuid;

use super::MemoryListSnapshotRow;

/// A strict interpretation of one immutable PersistenceKit snapshot. The
/// provider applies the requested scope while building this complete,
/// authorized inventory and fails rather than omitting corrupt relevant data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryListSnapshot {
    pub estate_id: Uuid,
    pub authorization_generation: String,
    pub drawer_rows: usize,
    pub node_rows: usize,
    pub serialized_row_bytes: usize,
    pub rows: Vec<MemoryListSnapshotRow>,
}
