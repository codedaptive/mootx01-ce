//! Build a `SqliteStorage` around an opened connection.

use super::*;

/// Wrap an opened, keyed connection in a `SqliteStorage`: the connection-only
/// limits, the statement cache, the shared state, and (when the configuration
/// enables it) the present-read cache with its invalidator. Writes nothing to
/// the file. `phase` records whether the connection came from the ordinary
/// open or the admission open.
pub(super) fn assemble_storage(
    config: EstateConfiguration,
    encryption_pending: bool,
    conn: Connection,
    phase: OpenPhase,
) -> StorageResult<SqliteStorage> {
    conn.set_limit(rusqlite::limits::Limit::SQLITE_LIMIT_LENGTH, i32::MAX)
        .map_err(|e| map_sql_err(e, "<set_limit>"))?;
    // Statement cache sized for the estate schema's statement variety (one
    // cached statement per distinct SQL text: per-table insert/upsert/update/
    // delete/select shapes). rusqlite's default of 16 evicts constantly on a
    // 20+-table schema; 128 keeps the working set resident so bulk loops
    // parse each statement once (best-practices §5 prepared-statement reuse).
    conn.set_prepared_statement_cache_capacity(128);
    let observers = Arc::new(ObserverRegistry::default());
    let mut storage = SqliteStorage {
        config,
        encryption_pending,
        inner: Arc::new(Mutex::new(Inner {
            conn,
            schema: None,
            table_kit_ids: BTreeMap::new(),
            table_registration_ids: BTreeMap::new(),
            tx_depth: 0,
            pending_changes: Vec::new(),
            change_marks: Vec::new(),
            table_declaration_undos: Vec::new(),
            table_declaration_undo_marks: Vec::new(),
            observers: observers.clone(),
            poisoned: false,
            ended: false,
            #[cfg(any(test, feature = "test-support"))]
            disk_full_at_write: None,
            #[cfg(any(test, feature = "test-support"))]
            disk_full_at_pre_read: false,
            #[cfg(any(test, feature = "test-support"))]
            fail_next_catalog_read: false,
            #[cfg(any(test, feature = "test-support"))]
            fail_next_window_statement: false,
            bulk_depth: 0,
            bulk_synchronous_prior: None,
            relaxed_bracket_open: false,
            #[cfg(any(test, feature = "test-support"))]
            fail_next_synchronous_restores: 0,
            bulk_checkpoints: 0,
            commits: 0,
            deferred_depth: 0,
            deferred_pages: 0,
            indices_dropped: BTreeMap::new(),
            open_existing_indices: BTreeMap::new(),
            phase,
            read_snapshot_owner: None,
            skip_summary_sink: None,
        })),
        observers,
        tx_coord: Arc::new(TxCoordinator::new()),
        cache: None,
        invalidator: None,
    };
    if storage.config.cache_config.enabled {
        let cache = Arc::new(CachingRowStore::new(storage.base_row_store(), storage.config.cache_config.clone()));
        let observers = storage.observers.clone();
        let (subscription_id, receiver) = observers.observe_all();
        storage.invalidator = Some(crate::cache_invalidator::CacheInvalidatorRunner::start(
            &cache, receiver, move || observers.unsubscribe_all(subscription_id),
        ));
        storage.cache = Some(cache);
    }
    Ok(storage)
}
