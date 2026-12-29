// The run report a migration record describes.

use super::{SharedContentMigrationRecord, SharedContentMigrationReport};

pub(super) fn report_for(record: &SharedContentMigrationRecord) -> SharedContentMigrationReport {
    SharedContentMigrationReport {
        state: record.state,
        legacy_chunk_count: record
            .legacy_chunk_count
            .unwrap_or(record.legacy_chunk_ids.len()),
        legacy_vector_key_count: record
            .legacy_vector_key_count
            .unwrap_or(record.legacy_vector_keys.len()),
        rebuilt_content_count: record.rebuilt_content_count,
        estimated_reclaimable_bytes: record.estimated_reclaimable_bytes,
    }
}
