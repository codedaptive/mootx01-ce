// `EstateAdmin::make_storage`: the backing storage and DrawerStore a provision opens over.

use std::sync::Arc;

use genius_locus_kit::NewEstateDatabase;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::EstateEncryptionConfig;

use super::new_database::{new_in_memory_database, new_sqlite_database};
use super::{AdminError, EstateAdmin};
use crate::admin_payloads::EstateBackendKind;
use crate::new_estate_posture::NewEstatePosture;

/// The busy-timeout for SQLite-backed admin estates, in seconds. Matches the
/// 5-second default the ARIA_MCP Rust server uses for its SQLite estates.
const SQLITE_BUSY_TIMEOUT_SECS: f64 = 5.0;

impl EstateAdmin {
    /// Construct the cache-on backing storage for `estate_id` and the DrawerStore over
    /// it for the requested backend.
    ///
    /// Returns `(new_database, store, storage)` where `new_database` is GLK's proof that
    /// the database was new, `store` is the `DrawerStore` the estate
    /// opens over and `storage` is the raw `Storage` handle the coordinator wires
    /// the Corpus/VectorStore on AND the cache-introspection seam inspects. The
    /// same configured storage backs both: the in-memory path wraps the configured
    /// `InMemoryStorage` as an `InMemoryDrawerStore` and hands the raw `Storage`
    /// clone through — the construction shape the Rust GLK `provision` expects.
    ///
    /// Both backends apply identical caching semantics: the resolved `cache_config`
    /// is threaded into their `EstateConfiguration`, and `Storage::row_store()`
    /// wraps the backing store in a `CachingRowStore` LRU hot tier when
    /// `cache_config.enabled` is true. The predicate is the same for InMemory and
    /// SQLite (`inmemory.rs` / `sqlite.rs`, same branch on `cache_config.enabled`).
    ///
    /// `now_secs` is the provision instant in epoch seconds. It is converted once here to
    /// the epoch milliseconds LocusKit's stores take, and seeds the new estate's manifest
    /// `created_at`/`last_modified` and the estate clock. A `now_secs` out of range for
    /// epoch milliseconds is `AdminError::InvalidRequest`, and nothing is created.
    ///
    /// The token is read before the drawer store opens, because opening it writes tables.
    /// A database that is not new, or cannot be classified, is `AdminError::EngineFailure`
    /// and no store opens on it.
    ///
    /// - InMemory: `InMemoryStorage::new(config)` with the resolved cache config. GLK's
    ///   `classify` mints the token from that storage, then
    ///   `InMemoryDrawerStore::with_storage` opens the LocusKit schema over it.
    pub(super) fn make_storage(
        &self,
        backend: EstateBackendKind,
        estate_id: uuid::Uuid,
        now_secs: i64,
    ) -> Result<(NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>), AdminError> {
        let now_ms = now_secs.checked_mul(1000).ok_or_else(|| AdminError::InvalidRequest {
            detail: format!("now ({now_secs}) is out of range for epoch milliseconds"),
        })?;
        match backend {
            EstateBackendKind::InMemory => {
                // Pass the resolved cache config so InMemoryStorage::row_store
                // wraps the bare store in the tested CachingRowStore hot tier when
                // enabled. The live resident host runs with the cache ON.
                let mut config = EstateConfiguration::new(estate_id, BackendConfiguration::InMemory);
                config.cache_config = self.cache_config.clone();
                let storage = Arc::new(InMemoryStorage::new(config));
                let new_database = new_in_memory_database(storage.as_ref())?;
                // The DrawerStore opens over the SAME configured storage so the
                // estate's row path goes through the CachingRowStore tier.
                let drawer_store = InMemoryDrawerStore::with_storage(
                    Arc::clone(&storage),
                    // First open stamps the manifest created_at/last_modified and seeds
                    // the estate clock from this epoch-ms instant.
                    now_ms,
                    None,
                )
                .map_err(|e| AdminError::EngineFailure {
                    reason: format!("InMemoryDrawerStore::with_storage failed: {e:?}"),
                })?;
                let store: Arc<dyn DrawerStore> = Arc::new(drawer_store);
                let storage_dyn: Arc<dyn Storage> = storage;
                Ok((new_database, store, storage_dyn))
            }
            EstateBackendKind::Sqlite => {
                let (posture, key) = self.new_estate_key()?;
                let encryption_config = match (posture, key) {
                    (NewEstatePosture::Encrypted, Some(key)) => {
                        EstateEncryptionConfig::full_database_with_key(key)
                    }
                    (NewEstatePosture::Encrypted, None) => {
                        return Err(AdminError::EstateKeyUnavailable {
                            reason: "the key step returned no key".to_string(),
                        })
                    }
                    (NewEstatePosture::Plaintext | NewEstatePosture::Off, _) => {
                        EstateEncryptionConfig::off()
                    }
                };
                std::fs::create_dir_all(&self.estates_directory).map_err(|e| {
                    AdminError::EngineFailure {
                        reason: format!(
                            "create estates directory {:?} failed: {e}",
                            self.estates_directory
                        ),
                    }
                })?;
                let path = format!(
                    "{}/{}.sqlite",
                    self.estates_directory.trim_end_matches('/'),
                    estate_id
                );
                let new_database = new_sqlite_database(&path)?;
                let mut config = EstateConfiguration::new(
                    estate_id,
                    BackendConfiguration::Sqlite {
                        path: path.clone(),
                        busy_timeout_secs: SQLITE_BUSY_TIMEOUT_SECS,
                    },
                );
                config.cache_config = self.cache_config.clone();
                config.encryption_config = encryption_config;
                let drawer_store =
                    SqliteDrawerStore::from_path_with_config(config, now_ms, None)
                        .map_err(|e| AdminError::EngineFailure {
                            reason: format!(
                                "SqliteDrawerStore::from_path_with_config failed: {e:?}"
                            ),
                        })?;
                let storage = drawer_store.storage().ok_or_else(|| AdminError::EngineFailure {
                    reason: "SqliteDrawerStore::storage returned no backing Storage".to_string(),
                })?;
                let store: Arc<dyn DrawerStore> = Arc::new(drawer_store);
                Ok((new_database, store, storage))
            }
        }
    }
}
