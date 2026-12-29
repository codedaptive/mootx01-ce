//! Fixtures shared by the in-memory drawer store test parts: the clock, the store openers, test ids, sample drawers, the S-3 refusal check, the ever-accepted and tunnel fixtures, the conflict pair key and the setSubject audit-failing storage.
//! It stays over 150 lines: it is the one support file of `tests/` (small-files rule 4).
use super::*;

pub(super) const NOW: i64 = 1_700_000_000;

// open_store returns InMemoryDrawerStore — the public newtype.  Tests
// that need to share storage across two opens use DrawerStoreCore::open_over
// directly (it is pub(crate) and therefore reachable here).
pub(super) fn open_store() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(NOW, None).unwrap()
}

/// Deterministic test UUID from a short label, so tests can keep
/// using readable ids ("d1") while the stored row id is a real UUID
/// (capture is a gated write and requires a UUID row identity).
pub(super) fn tid(label: &str) -> String {
    // Deterministic UUID from a label without needing the uuid v5
    // feature. Builds on the FNV-1a 64-bit primitive (offset basis +
    // prime, same constants as substrate_types::fnv::hash64), but is
    // *not* a pure FNV-1a string hash: it interleaves the hash-step
    // with byte placement to scatter influence across all 16 output
    // bytes. Keeping it inline here — refactoring to call `hash64`
    // would change the output bytes and break the determinism
    // contract these test UUIDs encode. Stable across runs.
    let mut bytes = [0u8; 16];
    let mut h: u64 = 0xcbf29ce484222325;
    for (i, b) in label.bytes().enumerate() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i % 16] ^= (h & 0xff) as u8;
        bytes[(i + 7) % 16] ^= ((h >> 32) & 0xff) as u8;
    }
    // Mix the hash across all bytes so short labels differ well.
    // The loop uses `i` both to read and write bytes[i], so a direct
    // iterator would need split borrows. The range loop is correct here.
    #[allow(clippy::needless_range_loop)]
    for i in 0..16 {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i] = bytes[i].wrapping_add((h & 0xff) as u8);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // variant
    Uuid::from_bytes(bytes).to_string()
}

pub(super) fn sample_drawer(id: &str, wing: &str, room: &str, content: &str) -> Drawer {
    // If the caller passed a UUID already, keep it; otherwise derive a
    // deterministic UUID from the label.
    let resolved = match Uuid::parse_str(id) {
        Ok(_) => id.to_string(),
        Err(_) => tid(id),
    };
    // parent_node_id is a deterministic test value derived from
    // wing+room so tests that group by parent_node_id remain stable.
    let parent_id = tid(&format!("node-{}-{}", wing, room));
    let mut d = Drawer::new(&resolved, content, &parent_id, "alice", NOW, "test-v1");
    d.udc_code = "001".to_string();
    d
}

/// Seed a node tree for tests: root → wing (depth=1) → room (depth=2).
/// Returns the room node ID string. The wing and room display names
/// are stored as-is; lookup_name is normalized. The returned room
/// node ID matches what sample_drawer produces for the same wing/room.
fn seed_node_tree(store: &InMemoryDrawerStore, wing: &str, room: &str) -> String {
    use crate::node_store::NodeStore;
    let storage = Arc::clone(store.storage());
    let ns = NodeStore::new(storage, None);
    let root = ns.create_root("Estate", NOW).unwrap();
    let wing_node = ns.create_node(wing, root.id, NOW).unwrap();
    let room_node = ns.create_node(room, wing_node.id, NOW).unwrap();
    room_node.id.to_string()
}

/// Seed nodes and create a drawer whose parent_node_id points to the
/// room node. Replaces sample_drawer for tests that need node-tree
/// resolution (drawers_in_wing, drawers_in_wing_room, list_wings, etc.).
pub(super) fn sample_drawer_with_nodes(
    store: &InMemoryDrawerStore,
    id: &str,
    wing: &str,
    room: &str,
    content: &str,
) -> Drawer {
    let room_node_id = seed_node_tree(store, wing, room);
    let resolved = match Uuid::parse_str(id) {
        Ok(_) => id.to_string(),
        Err(_) => tid(id),
    };
    let mut d = Drawer::new(&resolved, content, &room_node_id, "alice", NOW, "test-v1");
    d.udc_code = "001".to_string();
    d
}

pub(super) fn assert_ever_accepted_refusal(err: LocusKitError, from: State) {
    match err {
        LocusKitError::DisciplineViolation { from: f, to, reason } => {
            assert_eq!(f, from.raw_value());
            assert_eq!(to, State::Tombstoned.raw_value());
            assert_eq!(reason, crate::drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL);
        }
        other => panic!("expected the S-3 ever-accepted refusal, got {other:?}"),
    }
}

pub(super) fn dreamed_tunnel(id: &str) -> Tunnel {
    let mut t = Tunnel::new(
        id.to_string(), "src".to_string(), "r1".to_string(),
        "tgt".to_string(), "r2".to_string(), format!("edge-{}", id),
        "bilby".to_string(), NOW,
    );
    // stamp dreamed provenance (bit 0 of provenance_bitmap)
    t = t.with_dreamed_provenance();
    t
}

pub(super) fn declared_tunnel(id: &str) -> Tunnel {
    Tunnel::new(
        id.to_string(), "src".to_string(), "r1".to_string(),
        "tgt".to_string(), "r2".to_string(), format!("edge-{}", id),
        "bilby".to_string(), NOW,
    )
    // provenance_bitmap = 0 (is_dreamed = false)
}

/// Build a tunnel with a specific TunnelLifecycle encoded in bits 3–5.
pub(super) fn tunnel_with_lifecycle(id: &str, lifecycle: crate::tunnel_operational::TunnelLifecycle) -> Tunnel {
    let mut t = declared_tunnel(id);
    t.operational_bitmap = (lifecycle.raw_value() as i64) << 3;
    t
}

// Helper: open a store seeded with a specific `now`.
pub(super) fn open_store_at(now: i64) -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(now, None).unwrap()
}

/// The hunt's canonical pair spelling for two drawer ids.
pub(super) fn conflict_pair_key(a: &str, b: &str) -> String {
    let mut ordered = [a.to_lowercase(), b.to_lowercase()];
    ordered.sort();
    format!("{}||{}", ordered[0], ordered[1])
}

pub(super) const EVER_TARGET: &str = "a1a1a1a1-a1a1-4a1a-8a1a-a1a1a1a1a1a1";

pub(super) const EVER_HEAD: &str = "b2b2b2b2-b2b2-4b2b-8b2b-b2b2b2b2b2b2";

/// The ways out of accepted (LOCUSKIT_SPEC § S-3 protects the row):
/// contest, supersede, withdraw and decay.
pub(super) const EVER_EXITS: [(State, RowVerb); 4] = [
    (State::Contested, RowVerb::Contest),
    (State::Superseded, RowVerb::Supersede),
    (State::Withdrawn, RowVerb::Retract),
    (State::Decayed, RowVerb::Decay),
];

/// A drawer at trust canonical (raw 3 at shift 18), so S-1 admits accepted.
pub(super) fn ever_drawer(id: &str, lineage: Uuid) -> Drawer {
    let mut d = sample_drawer(id, "w", "k", &format!("content-{id}"));
    d.adjective_bitmap = 3 << 18;
    d.lineage_id = lineage;
    d
}

pub(super) fn accept_then_leave(store: &InMemoryDrawerStore, id: &str, state: State, verb: RowVerb) {
    store.mutate_state(id, State::Accepted, RowVerb::Promote, "test", None, NOW + 100).unwrap();
    store.mutate_state(id, state, verb, "test", None, NOW + 200).unwrap();
}

/// Overwrite the stored operational bitmap below the store, as a row that
/// predates bit 31 (cleared) or a synced row (set) would hold it.
pub(super) fn set_operational(store: &InMemoryDrawerStore, id: &str, value: i64) {
    let mut vals = BTreeMap::new();
    vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(value));
    store.storage().row_store().update(
        T_DRAWERS, vals,
        &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.to_string())),
    ).unwrap();
}

/// AuditLog wrapper that refuses to append `"setSubject"` events and
/// delegates everything else, so the gated capture's genesis event
/// still seals and the fixture drawer can be added normally. Forces
/// the failure at the production append site INSIDE the transaction,
/// proving the column write rolls back with it.
struct SetSubjectAppendRefusingAuditLog {
    inner: Arc<dyn persistence_kit::audit_log::AuditLog>,
}

impl persistence_kit::audit_log::AuditLog for SetSubjectAppendRefusingAuditLog {
    fn append(&self, event: PkAuditEvent) -> persistence_kit::error::StorageResult<()> {
        if event.verb == "setSubject" {
            return Err(persistence_kit::error::StorageError::BackendUnavailable {
                reason: "injected setSubject audit-append failure".to_string(),
            });
        }
        self.inner.append(event)
    }
    fn append_batch(
        &self,
        events: Vec<PkAuditEvent>,
    ) -> persistence_kit::error::StorageResult<()> {
        self.inner.append_batch(events)
    }
    fn iterate(
        &self,
        after: Option<substrate_types::hlc::HLC>,
        row_id: Option<persistence_kit::types::RowKey>,
        limit: usize,
    ) -> persistence_kit::error::StorageResult<Vec<PkAuditEvent>> {
        self.inner.iterate(after, row_id, limit)
    }
    fn events_for_row(
        &self,
        row_id: persistence_kit::types::RowKey,
    ) -> persistence_kit::error::StorageResult<Vec<PkAuditEvent>> {
        self.inner.events_for_row(row_id)
    }
    fn row_ids_with_audit_verbs(
        &self,
        row_ids: &[persistence_kit::types::RowKey],
        verbs: &[&str],
    ) -> persistence_kit::error::StorageResult<
        std::collections::HashSet<persistence_kit::types::RowKey>,
    > {
        self.inner.row_ids_with_audit_verbs(row_ids, verbs)
    }
    fn count(&self) -> persistence_kit::error::StorageResult<usize> {
        self.inner.count()
    }
}

/// Storage wrapper over a real InMemoryStorage whose `audit_log()`
/// (both direct and transactional) refuses `"setSubject"` appends.
pub(super) struct SetSubjectAuditFailingStorage {
    pub(super) inner: Arc<InMemoryStorage>,
}

impl SetSubjectAuditFailingStorage {
    fn failing_log(
        log: Arc<dyn persistence_kit::audit_log::AuditLog>,
    ) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
        Arc::new(SetSubjectAppendRefusingAuditLog { inner: log })
    }
}

/// Transaction view handed to the block: same row/blob stores as the
/// real transaction, failing audit log.
struct FailingTxnView<'a> {
    inner: &'a dyn persistence_kit::storage::StorageTransaction,
}

impl persistence_kit::storage::StorageTransaction for FailingTxnView<'_> {
    fn row_store(&self) -> Arc<dyn persistence_kit::row_store::RowStore> {
        self.inner.row_store()
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
        SetSubjectAuditFailingStorage::failing_log(self.inner.audit_log())
    }
}

impl Storage for SetSubjectAuditFailingStorage {
    fn configuration(&self) -> &persistence_kit::storage::EstateConfiguration {
        self.inner.configuration()
    }
    fn has_no_tables(&self) -> persistence_kit::error::StorageResult<bool> {
        self.inner.has_no_tables()
    }
    fn row_store(&self) -> Arc<dyn persistence_kit::row_store::RowStore> {
        Storage::row_store(&*self.inner)
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> {
        Storage::blob_store(&*self.inner)
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
        Self::failing_log(Storage::audit_log(&*self.inner))
    }
    fn observer(&self) -> Arc<dyn persistence_kit::observer::StorageObserver> {
        self.inner.observer()
    }
    fn open(
        &self,
        schema: &persistence_kit::schema::SchemaDeclaration,
    ) -> persistence_kit::error::StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> persistence_kit::error::StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> persistence_kit::error::StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> persistence_kit::error::StorageResult<persistence_kit::storage::SchemaKitRenameOutcome>
    {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(
        &self,
        schema: &persistence_kit::schema::SchemaDeclaration,
    ) -> persistence_kit::error::StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(
            &dyn persistence_kit::storage::StorageTransaction,
        ) -> persistence_kit::error::StorageResult<()>,
    ) -> persistence_kit::error::StorageResult<()> {
        self.inner
            .transaction(isolation, &mut |txn| block(&FailingTxnView { inner: txn }))
    }
    fn open_existing_for_upgrade(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> persistence_kit::error::StorageResult<bool> { self.inner.database_has_user_tables() }
}
