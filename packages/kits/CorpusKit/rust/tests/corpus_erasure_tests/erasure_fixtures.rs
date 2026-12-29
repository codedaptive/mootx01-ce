// Erasure fixtures: the key spellings, racing storage and row readers the corpus-erasure test files use.
// Past 150 lines: the fixtures the corpus-erasure test files share; one setup file keeps them in one place.
use super::*;

/// V1: the UUIDv5 fact key of source-S at its own stamp (100, 0, 1).
pub(crate) const V1_ERASURE_UUID: &str = "691659EF-2F6E-59C5-8109-AEECB39D7D2F";

/// A chunk row of `source_id` at physical time `physical` whose full-width `logical_count`
/// column holds 2^31, one past i32: its stamp cannot be read. The packed `hlc` column carries
/// logical 0.
pub(crate) fn unreadable_stamp_chunk(source_id: &str, text: &str, physical: i64) -> BTreeMap<String, TypedValue> {
    let mut row = c_origin_chunk(source_id, text, hlc(physical, 0, 1));
    row.insert("logical_count".into(), TypedValue::Int(i64::from(i32::MAX) + 1));
    row
}

/// The (table_name, row_key) pairs queued in the device's `_fed_outbox`, read through the row
/// store with no ConvergenceKit read path. The Rust engine writes the lowercase key spelling.
pub(crate) fn fed_outbox_keys(device: &Device) -> BTreeSet<(String, String)> {
    device
        .storage
        .row_store()
        .query("_fed_outbox", None, &[], None, None)
        .expect("read _fed_outbox")
        .into_iter()
        .map(|row| match (row.values.get("table_name"), row.values.get("row_key")) {
            (Some(TypedValue::Text(table)), Some(TypedValue::Text(key))) => (table.clone(), key.clone()),
            other => panic!("_fed_outbox row without text table_name/row_key: {other:?}"),
        })
        .collect()
}

/// The four spellings a peer may send a key in: the typed UUID, and its canonical text in
/// upper, lower and mixed case.
pub(crate) const SPELLINGS: [&str; 4] = ["typed", "upper", "lower", "mixed"];

/// The conflict columns a caller other than an appendOnly engine might name: a non-key column
/// shared by every chunk of a source, and none at all.
pub(crate) fn m2_conflict_columns() -> [Vec<String>; 2] {
    [vec!["source_id".to_string()], Vec::new()]
}

/// The id of `row` spelled as text: upper case, or lower case.
pub(crate) fn id_as_text(row: &BTreeMap<String, TypedValue>, upper: bool) -> TypedValue {
    let text = row_id(row).hyphenated().to_string();
    TypedValue::Text(if upper { text.to_uppercase() } else { text.to_lowercase() })
}

/// The requested key a race targets, the winner planted there between the lookup and the insert,
/// and what the wrapper saw. Shared by the wrapper's row store.
pub(crate) struct RequestedKeyRace {
    pub(crate) key: Uuid,
    pub(crate) winner: BTreeMap<String, TypedValue>,
    pub(crate) attempts: AtomicUsize,
    pub(crate) duplicate: AtomicBool,
}

/// A `Storage` that delegates every call to `base`, with a row store that races the requested key.
pub(crate) struct RacingStorage {
    pub(crate) base: Arc<dyn Storage>,
    pub(crate) race: Arc<RequestedKeyRace>,
}

/// A row store that delegates to `base`. At the insert of the requested key it first plants the
/// winner through `base`, so the real backend refuses the requested insert with `DuplicateKey`.
/// This deterministically exercises post-conflict validation without thread scheduling or a fabricated error.
pub(crate) struct RacingRows {
    base: Arc<dyn RowStore>,
    race: Arc<RequestedKeyRace>,
}

impl RowStore for RacingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        if table != "corpus_erasures" || values.get("id") != Some(&TypedValue::Uuid(self.race.key)) {
            return self.base.insert(table, values);
        }
        self.race.attempts.fetch_add(1, Ordering::SeqCst);
        self.base.insert(table, self.race.winner.clone()).expect("plant the racing winner after the lookup");
        let result = self.base.insert(table, values);
        self.race.duplicate.store(matches!(&result, Err(StorageError::DuplicateKey { .. })), Ordering::SeqCst);
        result
    }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.base.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.base.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.base.delete(t, p)
    }
    fn query(
        &self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.base.query(t, p, o, l, f)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.base.count(t, p)
    }
}

impl Storage for RacingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RacingRows { base: self.base.row_store(), race: Arc::clone(&self.race) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.base.current_schema_version_for(kit_id) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.base.table_exists(name) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing(schema) }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.base.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(schema) }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.base.transaction(isolation, block)
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_bulk_writes(block)
    }
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.base.with_deferred_checkpoints(wal_pages, block)
    }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> {
        self.base.estimated_reclaimable_bytes()
    }
    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> {
        self.base.perform_maintenance(progress, should_cancel)
    }
}

/// § 13 T1: spellings of `chunks` other than the lower-case name. SQLite resolves a table name
/// without regard to ASCII case, so each names the `chunks` table.
pub(crate) const T1_CHUNKS: [&str; 3] = ["CHUNKS", "Chunks", "cHuNkS"];

/// § 13 T1: spellings of `corpus_erasures` other than the lower-case name, each naming that
/// table on SQLite.
pub(crate) const T1_ERASURES: [&str; 3] = ["CORPUS_ERASURES", "Corpus_Erasures", "corpus_ERASURES"];

/// The `{id}`-only upsert a remote local scrub ships for one chunk.
pub(crate) fn id_only(id: Uuid) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".to_string(), TypedValue::Uuid(id))])
}
