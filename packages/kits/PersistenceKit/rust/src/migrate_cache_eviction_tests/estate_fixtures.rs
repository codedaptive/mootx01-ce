//! Estate fixtures: the backends' probe seam, the cached SQLite and InMemory configurations, and the seeded warm or uncached opens.

use super::*;

/// The crate-private seams both backends expose under `cfg(test)`.
pub(super) trait Probed {
    fn invalidator_probe(&self) -> Option<InvalidatorProbe>;
    fn base_rows(&self) -> Arc<dyn RowStore>;
}

impl Probed for SqliteStorage {
    fn invalidator_probe(&self) -> Option<InvalidatorProbe> {
        self.cache_invalidator_probe()
    }

    fn base_rows(&self) -> Arc<dyn RowStore> {
        self.base_row_store()
    }
}

impl Probed for InMemoryStorage {
    fn invalidator_probe(&self) -> Option<InvalidatorProbe> {
        self.cache_invalidator_probe()
    }

    fn base_rows(&self) -> Arc<dyn RowStore> {
        self.base_row_store()
    }
}

pub(super) fn cache_on() -> EstateCacheConfig {
    EstateCacheConfig::new(true, 10_000_000, 2)
}

pub(super) fn estate_path(dir: &ScratchDir) -> String {
    dir.file("estate.sqlite")
}

pub(super) fn sqlite_config(dir: &ScratchDir) -> EstateConfiguration {
    let backend = BackendConfiguration::Sqlite {
        path: estate_path(dir),
        busy_timeout_secs: 5.0,
    };
    let mut config = EstateConfiguration::new(Uuid::new_v4(), backend);
    config.cache_config = cache_on();
    config
}

pub(super) fn inmemory_config() -> EstateConfiguration {
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    config.cache_config = cache_on();
    config
}

/// Seeds row `id` at v1, stops the storage's invalidator, and warms the row.
///
/// The seed write's `TableChange` is applied by the runner on its own thread.
/// `close()` joins that runner, so the seed's eviction cannot run after the warm
/// read. The storage keeps working after `close()`.
pub(super) fn open_seed_warm<S: Storage + Probed>(storage: &S, id: Uuid) -> (Arc<dyn RowStore>, Arc<CachingRowStore>) {
    storage.open(&items_v1()).expect("open v1");
    let rows = storage.row_store();
    rows.insert("items", seed_row(id)).expect("seed row");
    storage.close().expect("close stops the invalidator");

    let hot = storage
        .invalidator_probe()
        .expect("caching enabled: an invalidator runs")
        .caching_row_store()
        .expect("caching enabled: the hot tier is reachable");
    let warm = read_row(&*rows, id);
    assert_eq!(
        warm.values.get("note"),
        Some(&TypedValue::Text("stale-note".to_string())),
        "precondition: the warm read sees the seeded note"
    );
    assert!(
        hot.is_cached("items", id),
        "precondition: row {id} is in the hot tier before the schema change; \
         otherwise the eviction under test would prove nothing"
    );
    (rows, hot)
}

pub(super) fn open_uncached_seed(dir: &ScratchDir) -> (SqliteStorage, Arc<dyn RowStore>, Uuid) {
    let mut config = sqlite_config(dir);
    config.cache_config = EstateCacheConfig::disabled();
    let storage = SqliteStorage::new(config).expect("open uncached sqlite storage");
    assert!(storage.invalidator_probe().is_none(), "row caching is disabled");
    storage.open(&items_v1()).expect("open v1");
    let rows = storage.row_store();
    let id = Uuid::new_v4();
    rows.insert("items", seed_row(id)).expect("seed row");
    (storage, rows, id)
}
