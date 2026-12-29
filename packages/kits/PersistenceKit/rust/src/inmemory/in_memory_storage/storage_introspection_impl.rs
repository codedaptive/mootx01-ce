//! `impl StorageIntrospection for InMemoryStorage`: the in-memory health statistics.

use super::InMemoryStorage;

// ─────────────────────────────────────────────────────────────────────
// StorageIntrospection — DB-layer health statistics for InMemory.
// ─────────────────────────────────────────────────────────────────────

impl crate::introspection::StorageIntrospection for InMemoryStorage {
    /// Capture a point-in-time snapshot of InMemory backend health.
    ///
    /// logical_size_bytes: approximate in-memory footprint. Estimated as
    /// 256 bytes per row (a conservative average for BTreeMap<String, TypedValue>
    /// overhead per row) plus the exact byte count of stored blobs. This is a
    /// relative health signal, not a precise allocator measurement.
    ///
    /// row_count: sum of all row counts across all tables.
    /// blob_count: number of blob entries.
    /// transaction_rollback_count: incremented by `transaction()` on error.
    ///
    /// All SQLite- and PostgreSQL-specific fields are None.
    fn stats(&self, now_secs: i64) -> crate::error::StorageResult<crate::introspection::StorageStats> {
        use crate::introspection::StorageStats;

        let state = self.state.lock().unwrap();

        let row_count: usize = state.tables.values().map(|t| t.rows.len()).sum();
        let blob_count: usize = state.blobs.len();

        // Approximate size: 256 B average per row + exact blob bytes.
        let blob_bytes: i64 = state.blobs.values().map(|b| b.len() as i64).sum();
        let approx_bytes: i64 = row_count as i64 * 256 + blob_bytes;

        let rollback = *self.rollback_count.lock().unwrap();

        Ok(StorageStats {
            logical_size_bytes: approx_bytes,
            page_size: None,
            page_count: None,
            freelist_page_count: None,
            wal_frame_count: None,
            cache_hit_ratio: None,
            transaction_commit_count: None,
            transaction_rollback_count: Some(rollback),
            deadlock_count: None,
            lock_contention: None,
            row_count: Some(row_count),
            blob_count: Some(blob_count),
            captured_at_secs: now_secs,
        })
    }
}
