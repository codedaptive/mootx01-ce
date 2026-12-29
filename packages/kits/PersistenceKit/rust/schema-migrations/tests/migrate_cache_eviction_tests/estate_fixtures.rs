use super::*;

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

pub(super) fn open_seed_warm(storage: &SqliteStorage, id: Uuid) -> (Arc<dyn RowStore>, Arc<CachingRowStore>) {
    storage.open(&items_v1()).expect("open v1");
    let rows = storage.row_store();
    rows.insert("items", seed_row(id)).expect("seed row");
    storage.close().expect("close stops the invalidator");

    let hot = storage
        .cache_for_test()
        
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
    assert!(storage.cache_for_test().is_none(), "row caching is disabled");
    storage.open(&items_v1()).expect("open v1");
    let rows = storage.row_store();
    let id = Uuid::new_v4();
    rows.insert("items", seed_row(id)).expect("seed row");
    (storage, rows, id)
}
