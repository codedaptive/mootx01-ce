use super::SqliteDrawerStore;
use crate::error::LocusKitError;
use persistence_kit::storage::EstateConfiguration;
use persistence_kit::SqliteStorage;
use std::sync::Arc;
use substrate_types::hlc::HLCGenerator;

impl SqliteDrawerStore {
    /// Open (creating if absent) the SQLite estate at `path`.
    ///
    /// `now` seeds the `created_at` / `last_modified` manifest rows on
    /// first open; subsequent opens leave those values unchanged.
    ///
    /// `hlc`: `None` = the estate's shared clock (`estate_clock`), seeded
    /// with `now` at open; `Some(gen)` = installed into that shared clock,
    /// which takes `gen`'s node and advances to at least its state.
    ///
    /// `busy_timeout_secs` is forwarded to SQLite's busy handler; 5.0
    /// is a reasonable default for single-process estates.
    pub fn from_path(
        path: &str,
        now: i64,
        hlc: Option<HLCGenerator>,
        busy_timeout_secs: f64,
    ) -> Result<Self, LocusKitError> {
        Self::from_path_with_install_key_backup(path, now, hlc, busy_timeout_secs, None)
    }

    /// Open (creating if absent) the SQLite estate at `path`, applying a
    /// caller-supplied `EstateConfiguration`.
    ///
    /// The `Sqlite` backend fields of `config` (path, busy_timeout_secs) are
    /// used to open the database. The `cache_config` field controls whether
    /// `SqliteStorage::row_store` wraps the backing store in a `CachingRowStore`
    /// LRU hot tier — identical to how `InMemoryStorage::row_store` applies the
    /// same predicate (`config.cache_config.enabled`). Pass a config with
    /// `EstateCacheConfig::new(true, ...)` to enable the hot tier; pass the
    /// default `EstateConfiguration` (cache disabled) for the bare path.
    ///
    /// The `encryption_config` and `novel_token_tagger` fields of `config` are
    /// forwarded verbatim into `SqliteStorage`.
    ///
    /// `now` and `hlc` follow the same conventions as `from_path`.
    ///
    /// # Caller responsibility
    ///
    /// The caller is responsible for ensuring `config.backend` is a
    /// `BackendConfiguration::Sqlite` variant whose `path` matches `path`.
    /// `SqliteStorage::new` will return `StorageError::BackendError` if the
    /// backend variant is not `Sqlite`.
    pub fn from_path_with_config(
        config: EstateConfiguration,
        now: i64,
        hlc: Option<HLCGenerator>,
    ) -> Result<Self, LocusKitError> {
        let storage = SqliteStorage::new(config).map_err(LocusKitError::Storage)?;
        Self::from_storage(Arc::new(storage), now, hlc, false)
    }
}
