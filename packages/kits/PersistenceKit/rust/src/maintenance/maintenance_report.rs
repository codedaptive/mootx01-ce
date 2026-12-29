//! MaintenanceReport: what a maintenance pass found and freed, and the no-op report.

/// Post-operation introspection: what the maintenance pass found and freed.
///
/// `reclaimed_bytes` is measured against the FILESYSTEM (database file +
/// WAL file before vs. after), not the logical page count — the exit
/// contract of the shared-content migration is that free pages are returned
/// to the filesystem, so the report proves exactly that.
#[derive(Debug, Clone, PartialEq)]
pub struct MaintenanceReport {
    /// Backend discriminator: "sqlite", "postgresql", or "inmemory".
    pub backend: String,
    /// True when a physical operation actually ran (SQLite). False for the
    /// explicit no-op backends.
    pub performed: bool,
    /// Human-readable note for the no-op cases; None when `performed`.
    pub note: Option<String>,
    pub page_size_bytes: i64,
    pub page_count_before: i64,
    pub page_count_after: i64,
    pub freelist_pages_before: i64,
    pub freelist_pages_after: i64,
    /// Database file size on disk (bytes), before/after.
    pub file_size_bytes_before: i64,
    pub file_size_bytes_after: i64,
    /// WAL file size on disk (bytes), before/after. 0 when absent.
    pub wal_bytes_before: i64,
    pub wal_bytes_after: i64,
    /// Filesystem bytes released: (file+WAL before) − (file+WAL after),
    /// floored at 0.
    pub reclaimed_bytes: i64,
    /// Wall-clock duration of the operation in seconds.
    pub duration_seconds: f64,
}

impl MaintenanceReport {
    /// The canonical no-op report for backends with nothing to reclaim.
    pub fn no_op(backend: &str, note: &str) -> Self {
        MaintenanceReport {
            backend: backend.to_string(),
            performed: false,
            note: Some(note.to_string()),
            page_size_bytes: 0,
            page_count_before: 0,
            page_count_after: 0,
            freelist_pages_before: 0,
            freelist_pages_after: 0,
            file_size_bytes_before: 0,
            file_size_bytes_after: 0,
            wal_bytes_before: 0,
            wal_bytes_after: 0,
            reclaimed_bytes: 0,
            duration_seconds: 0.0,
        }
    }
}
