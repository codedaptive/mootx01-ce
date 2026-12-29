use serde::Serialize;

/// Shared-content reclaim progress, reported by `moot_estate_status` when a
/// migration record exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharedContentMigration {
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_reclaimable_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reclaimed_bytes: Option<u64>,
}
