// The scratch estate each case opens, with or without a fault probe.
use super::*;

// ─── Estate ──────────────────────────────────────────────────────────────────

/// One on-disk estate, the store under test wrapped in a probe, and the path for raw
/// SQLite access. `_scratch` is declared last so the directory outlives the storage.
pub(crate) struct Estate {
    pub(crate) base: Arc<dyn Storage>,
    pub(crate) probe: Arc<Probe>,
    pub(crate) store: CorpusProviderCountsStore,
    pub(crate) path: String,
    pub(crate) _scratch: ScratchDir,
}

pub(crate) fn open_estate(tag: &str) -> Estate {
    open_estate_with(tag, true)
}

/// Opens a fresh SQLite estate and migrates the counts schema, plus the basis schema
/// when `with_basis` is set. Without the basis schema the required-table check fails.
pub(crate) fn open_estate_with(tag: &str, with_basis: bool) -> Estate {
    open_estate_with_cache(tag, with_basis, false)
}

pub(crate) fn open_estate_with_cache(tag: &str, with_basis: bool, cache: bool) -> Estate {
    let scratch = ScratchDir::new(tag);
    let path = scratch.file("estate.sqlite3");
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    config.cache_config = persistence_kit::EstateCacheConfig::new(cache, 1_048_576, 2);
    let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open SQLite estate"));
    base.migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("counts schema migrates");
    if with_basis {
        base.migrate(&BasisStore::schema_declaration())
            .expect("basis schema migrates");
    }
    let probe = Arc::new(Probe::default());
    let wrapped: Arc<dyn Storage> = Arc::new(ProbeStorage {
        inner: Arc::clone(&base),
        probe: Arc::clone(&probe),
    });
    Estate {
        base,
        probe,
        store: CorpusProviderCountsStore::new(wrapped),
        path,
        _scratch: scratch,
    }
}
