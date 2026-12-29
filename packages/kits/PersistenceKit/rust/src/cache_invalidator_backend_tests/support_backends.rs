//! Backend fixtures for the B-14 wiring tests: wait bounds, the backends, their seams and configurations.

use crate::cache_config::EstateCacheConfig;
use crate::cache_invalidator::InvalidatorProbe;
use crate::inmemory::InMemoryStorage;
use crate::row_store::RowStore;
use crate::sqlite::SqliteStorage;
use crate::storage::{BackendConfiguration, EstateConfiguration, Storage};
use crate::test_scratch::ScratchDir;
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

/// Longest wait for an invalidation before the polling check fails.
pub(super) const BOUND: Duration = Duration::from_secs(10);

/// Pause between polls. It spaces the reads and is never the assertion.
pub(super) const POLL: Duration = Duration::from_millis(1);

/// Foreign-write rounds per backend. Each round uses a fresh row.
pub(super) const ROUNDS: usize = 50;

/// Real time the idle-runner test watches the runner for. The assertion is the
/// number of loop passes over this window, which must be zero.
pub(super) const IDLE_WINDOW: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

/// The crate-private seams these tests drive, one impl per backend. Each impl
/// forwards to the inherent method of the same name on its storage type.
pub(super) trait Seams: Storage {
    fn invalidator_probe(&self) -> Option<InvalidatorProbe>;
    fn base_rows(&self) -> Arc<dyn RowStore>;
}

impl Seams for SqliteStorage {
    fn invalidator_probe(&self) -> Option<InvalidatorProbe> {
        self.cache_invalidator_probe()
    }

    fn base_rows(&self) -> Arc<dyn RowStore> {
        self.base_row_store()
    }
}

impl Seams for InMemoryStorage {
    fn invalidator_probe(&self) -> Option<InvalidatorProbe> {
        self.cache_invalidator_probe()
    }

    fn base_rows(&self) -> Arc<dyn RowStore> {
        self.base_row_store()
    }
}

/// A storage with caching on, built but not yet opened. `storage` is declared
/// first, so it drops before `_dir` removes the SQLite directory.
pub(super) struct Fixture {
    pub(super) storage: Arc<dyn Seams>,
    pub(super) _dir: Option<ScratchDir>,
}

pub(super) fn cache_on() -> EstateCacheConfig {
    EstateCacheConfig::new(true, 10_000_000, 2)
}

pub(super) fn sqlite_config(dir: &ScratchDir, cache: EstateCacheConfig) -> EstateConfiguration {
    sqlite_config_at(dir.file("estate.sqlite"), cache)
}

/// A plaintext SQLite configuration at `path`. A shard built this way and the
/// estate beside it both open plaintext, so `merge_shard` attaches the shard
/// with `KEY ''`.
pub(super) fn sqlite_config_at(path: String, cache: EstateCacheConfig) -> EstateConfiguration {
    let backend = BackendConfiguration::Sqlite {
        path,
        busy_timeout_secs: 5.0,
    };
    let mut config = EstateConfiguration::new(Uuid::new_v4(), backend);
    config.cache_config = cache;
    config
}

pub(super) fn inmemory_config(cache: EstateCacheConfig) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    config.cache_config = cache;
    config
}

pub(super) fn postgres_config(cache: EstateCacheConfig) -> EstateConfiguration {
    // PostgresStorage::new opens no connection (see postgres/pool_tests.rs
    // `pool_construction_is_lazy`), so this configuration needs no server.
    let backend = BackendConfiguration::Postgresql {
        connection_string: "postgres://nobody@127.0.0.1:1/nonexistent".into(),
        pool_size: 1,
        connection_timeout_secs: 0.1,
        idle_timeout_secs: 30.0,
    };
    let mut config = EstateConfiguration::new(Uuid::new_v4(), backend);
    config.cache_config = cache;
    config
}

pub(super) fn fixture(backend: Backend, cache: EstateCacheConfig) -> Fixture {
    match backend {
        Backend::Sqlite => {
            let dir = ScratchDir::new("pk_r14");
            let storage = SqliteStorage::new(sqlite_config(&dir, cache)).expect("open sqlite storage");
            Fixture {
                storage: Arc::new(storage),
                _dir: Some(dir),
            }
        }
        Backend::InMemory => Fixture {
            storage: Arc::new(InMemoryStorage::new(inmemory_config(cache))),
            _dir: None,
        },
    }
}
