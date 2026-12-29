//! `MemoryListSnapshotRow`: one public row of a captured inventory.

use uuid::Uuid;

use super::MemoryListProjection;

/// A public row materialized from a complete authorized snapshot. Projection
/// values intentionally retain JSON nulls: a missing key and a null key have
/// different transcript-list semantics and revision identities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryListSnapshotRow {
    pub memory_id: Uuid,
    /// The drawer's event time in epoch milliseconds. The listing orders on
    /// this value; the projection's `event_time` string is the same instant
    /// rendered to the second.
    pub event_time: i64,
    pub ancestry_ids: Vec<Uuid>,
    pub ancestry_names: Vec<String>,
    pub eligibility_state: String,
    pub visibility_state: String,
    pub projection: MemoryListProjection,
}
