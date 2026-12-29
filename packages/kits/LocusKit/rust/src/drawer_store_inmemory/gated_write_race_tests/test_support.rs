//! Fixtures shared by the gated-write race parts: the clock, the racing storage, the stored-row reads, the filed sibling, the identity row, the bit-31 race helpers and the Public exportability slot.
use super::*;

pub(super) const NOW: i64 = 1_700_000_000;

/// A storage that applies one pending drawer write the next time a
/// transaction opens, then runs the transaction on the inner storage.
pub(super) struct RacingStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) race: Mutex<Option<(String, BTreeMap<String, TypedValue>)>>,
}

impl Storage for RacingStorage {
    fn configuration(&self) -> &persistence_kit::storage::EstateConfiguration { self.inner.configuration() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::observer::StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        if let Some((id, values)) = self.race.lock().unwrap().take() {
            self.inner.row_store().update(T_DRAWERS, values,
                &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id)))?;
        }
        self.inner.transaction(isolation, block)
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
}

pub(super) fn stored_operational(storage: &dyn Storage, id: &str) -> i64 {
    let rows = storage.row_store().query(T_DRAWERS,
        Some(&StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.to_string()))),
        &[], Some(1), None).unwrap();
    i64_value_of(rows[0].get("operationalBitmap"))
}

pub(super) fn stored_row(storage: &dyn Storage, id: &str) -> BTreeMap<String, TypedValue> {
    storage.row_store().query(T_DRAWERS,
        Some(&StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.to_string()))),
        &[], Some(1), None).unwrap().remove(0).values
}

/// A racing store with one active drawer, and a peer's write that moves the
/// drawer's state field to `state` staged for the next transaction.
pub(super) fn raced_drawer(state: State) -> (Arc<dyn Storage>, Arc<RacingStorage>, InMemoryDrawerStore, String) {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let racing = Arc::new(RacingStorage { inner: inner.clone(), race: Mutex::new(None) });
    let store = InMemoryDrawerStore::with_dyn_storage(racing.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "racing content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    let adjective = i64_value_of(stored_row(inner.as_ref(), &id).get("adjectiveBitmap"));
    assert_eq!(adjective & 63, State::Active.raw_value(), "the caller sees an active drawer");
    *racing.race.lock().unwrap() = Some((id.clone(), BTreeMap::from([(
        "adjectiveBitmap".to_string(), TypedValue::Bitmap((adjective & !63) | state.raw_value()))])));
    (inner, racing, store, id)
}

/// A drawer at `id` in its own lineage, filed through the store. Returns
/// its stored lineage text.
pub(super) fn filed(store: &InMemoryDrawerStore, inner: &dyn Storage, id: &str, content: &str) -> TypedValue {
    let mut drawer = Drawer::new(id, content, &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    stored_row(inner, id).get("lineageID").cloned().unwrap()
}

/// A stored machine-fact row with its state raw in `adjectiveBitmap`. It is built
/// from `kg_fact_values`, so every column the identity match reads is the one a
/// stored fact carries.
pub(super) fn identity_row(raw: i64, subject: &str) -> StorageRow {
    let mut fact = KGFact::new(
        format!("stored-{raw}"),
        subject.to_string(),
        "p".to_string(),
        "o".to_string(),
        "src".to_string(),
        NOW,
    );
    fact.evidence_quote = "q".to_string();
    fact.source_digest = "d".to_string();
    fact.extraction_schema_version = "kgfact-extraction-v1".to_string();
    let mut values = kg_fact_values(&fact);
    values.insert("adjectiveBitmap".to_string(), TypedValue::Int(raw));
    StorageRow::new(values)
}

/// A racing store holding `count` plain drawers, and their ids.
pub(super) fn raced_store(count: usize) -> (Arc<dyn Storage>, Arc<RacingStorage>, InMemoryDrawerStore, Vec<String>) {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let racing = Arc::new(RacingStorage { inner: inner.clone(), race: Mutex::new(None) });
    let store = InMemoryDrawerStore::with_dyn_storage(racing.clone(), NOW, None).unwrap();
    let ids: Vec<String> = (0..count).map(|i| {
        let id = Uuid::new_v4().to_string();
        let mut drawer = Drawer::new(&id, format!("racing content {i}"), &Uuid::new_v4().to_string(),
            "alice", NOW, "test-v1");
        drawer.udc_code = "001".to_string();
        store.add_drawer(&drawer, NOW).unwrap();
        id
    }).collect();
    (inner, racing, store, ids)
}

/// Stage a peer's write that sets bit 31 on `id` the next time a
/// transaction opens.
pub(super) fn stage_peer_mark(inner: &dyn Storage, racing: &RacingStorage, id: &str) {
    let seen = stored_operational(inner, id);
    assert_eq!(seen & DrawerFeatureFlags::EVER_ACCEPTED, 0, "fixture: no mark before the race");
    *racing.race.lock().unwrap() = Some((id.to_string(), BTreeMap::from([(
        "operationalBitmap".to_string(), TypedValue::Bitmap(seen | DrawerFeatureFlags::EVER_ACCEPTED))])));
}

pub(super) fn assert_mark_survives(inner: &dyn Storage, racing: &RacingStorage, id: &str, writer: &str) {
    assert!(racing.race.lock().unwrap().is_none(), "{writer}: the race was applied");
    assert_ne!(stored_operational(inner, id) & DrawerFeatureFlags::EVER_ACCEPTED, 0,
        "{writer}: the peer's bit 31 survives");
}

/// One flag writer: its name, the bit it writes, whether it sets (true)
/// or clears it, and the call.
pub(super) type FlagWriter = (&'static str, i64, bool, fn(&InMemoryDrawerStore, &str));

/// The exportability slot (bits 12-17) at Public (32), cookbook §2.3.
pub(super) const PUBLIC_EXPORTABILITY: i64 = (crate::adjectives::AdjectiveExportability::Public as i64) << 12;
