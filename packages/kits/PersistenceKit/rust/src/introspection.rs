//! DB-layer stats introspection: the `StorageIntrospection` trait and `StorageStats` struct.
//!
//! The trait is synchronous (matching the Storage trait convention) because the
//! in-process backends do no real async I/O; it returns `StorageResult<StorageStats>`.
//!
//! Field availability by backend:
//!
//! | Field                     | SQLite | PostgreSQL | InMemory |
//! |---------------------------|--------|------------|----------|
//! | logical_size_bytes        |   ✓    |     ✓      |    ✓     |
//! | page_size                 |   ✓    |    None    |   None   |
//! | page_count                |   ✓    |    None    |   None   |
//! | freelist_page_count       |   ✓    |    None    |   None   |
//! | wal_frame_count           |   ✓    |    None    |   None   |
//! | cache_hit_ratio           |  None  |     ✓      |   None   |
//! | transaction_commit_count  |  None  |     ✓      |   None   |
//! | transaction_rollback_count|  None  |     ✓      |    ✓     |
//! | deadlock_count            |  None  |     ✓      |   None   |
//! | lock_contention           |   ✓    |     ✓      |   None   |
//! | row_count                 |  None  |    None    |    ✓     |
//! | blob_count                |  None  |    None    |    ✓     |
//! | vector_count              |  None  |    None    |    ✓     |
//! | captured_at_secs          |   ✓    |     ✓      |    ✓     |

mod storage_introspection;
mod storage_stats;

pub use storage_introspection::StorageIntrospection;
pub use storage_stats::StorageStats;
