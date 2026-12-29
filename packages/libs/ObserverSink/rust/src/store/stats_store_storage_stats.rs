//! `StatsStore::storage_stats`: the store's own SQLite backend health snapshot.

use super::StatsStore;

impl StatsStore {
    // MARK: - DB-layer health

    /// Capture a point-in-time snapshot of the store's own SQLite backend health.
    ///
    /// The manager (`moot-mgr`) calls this to report the stats store's own DB-layer
    /// health (WAL frame count, file size, page/freelist counts) in its status surface.
    /// This is the store's *own* storage — distinct from any observed estate's storage.
    ///
    /// `SqliteStorage` implements `StorageIntrospection` directly, so no downcast is
    /// needed. The SQLite backend always yields `Some(StorageStats)`.
    ///
    /// Determinism: `now_secs` is the Unix timestamp (seconds) to stamp on the
    /// snapshot. The caller owns the clock — never call `SystemTime::now()` inside
    /// this engine.
    ///
    /// Returns `Some(StorageStats)` on success, or `None` if the backend does not
    /// implement `StorageIntrospection` (cannot occur for the `SqliteStorage` backend,
    /// but the option keeps the API honest for future backends).
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened, or the storage error of the introspection read.
    pub fn storage_stats(
        &self,
        now_secs: i64,
    ) -> Result<Option<persistence_kit::StorageStats>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        use persistence_kit::StorageIntrospection;
        let stats = self.storage.stats(now_secs)?;
        Ok(Some(stats))
    }
}
