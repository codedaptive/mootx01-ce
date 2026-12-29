// What a shared-content migration run reports.

use super::SharedContentMigrationState;

#[derive(Debug, Clone, PartialEq)]
pub struct SharedContentMigrationReport {
    pub state: SharedContentMigrationState,
    pub legacy_chunk_count: usize,
    pub legacy_vector_key_count: usize,
    pub rebuilt_content_count: usize,
    pub estimated_reclaimable_bytes: Option<i64>,
}
