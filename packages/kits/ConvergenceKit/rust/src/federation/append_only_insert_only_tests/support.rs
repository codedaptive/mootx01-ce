//! Setup for `append_only_insert_only_tests`: the AppendOnly manifest, the
//! record builders and a sender and receiver paired over one relay.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Column, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage, StoragePredicate,
    TableDeclaration, TypedValue};
use std::collections::BTreeMap;

const KIT: &str = "append-only-kit";

/// An in-memory storage with `items` (id, body) open.
fn raw_storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    s.open(&SchemaDeclaration::new(KIT, 1, vec![TableDeclaration::new("items",
        vec![ColumnDeclaration::new("id", ColumnType::Uuid), ColumnDeclaration::new("body", ColumnType::Text)],
        vec!["id".to_string()])])).expect("open items schema");
    s
}

/// The AppendOnly manifest at `version`, with or without tombstones.
pub(super) fn manifest_at(tombstones: bool, version: i32) -> SyncManifest {
    let table = SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional)
        .with_conflict_policy(ConflictPolicy::AppendOnly);
    let table = if tombstones { table.with_tombstones() } else { table };
    SyncManifest::new(KIT, version, "zone", vec![table])
}

fn hlc(at: i64) -> HLC { HLC { physical_time: at, logical_count: 0, node_id: 1 } }

pub(super) fn record_at(row_id: Uuid, body: &str, at: i64, version: i32) -> SyncRecord {
    let values = BTreeMap::from([("id".to_string(), TypedValue::Uuid(row_id)),
        ("body".to_string(), TypedValue::Text(body.into()))]);
    SyncRecord::new("items", SyncEventKind::Update, row_id, Some(SyncValueMap::from_typed(values)), hlc(at),
        version, KIT)
}

pub(super) fn record(row_id: Uuid, body: &str, at: i64) -> SyncRecord { record_at(row_id, body, at, 1) }

pub(super) fn tombstone(row_id: Uuid, at: i64) -> SyncRecord {
    SyncRecord::new_tombstone("items", row_id, hlc(at), 1, KIT)
}

/// A sender and a receiver paired over one relay, both enabled at schema
/// version 1 under the AppendOnly manifest. The receiver runs on `raw`.
pub(super) struct Paired { sender: FederationSyncEngine, pub(super) receiver: FederationSyncEngine,
    pub(super) raw: Arc<dyn Storage>, pub(super) tombstones: bool }

pub(super) fn paired(tombstones: bool) -> Paired {
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    let raw = raw_storage();
    sender.enable(manifest_at(tombstones, 1), raw_storage()).expect("enable sender");
    receiver.enable(manifest_at(tombstones, 1), raw.clone()).expect("enable receiver");
    let family = crate::pairing::HyperplaneFamilySpec::new(42);
    sender.pair(&receiver, family.clone()).expect("pair sender");
    receiver.pair(&sender, family).expect("pair receiver");
    Paired { sender, receiver, raw, tombstones }
}

impl Paired {
    /// Send `record` through the sender's outbox and relay, then pull it.
    pub(super) fn deliver(&mut self, record: SyncRecord) -> SyncReceipt {
        self.sender.enqueue(record).expect("enqueue");
        self.sender.push().expect("push");
        self.receiver.pull().expect("pull")
    }

    /// Seed the held row through a pull and check it landed.
    pub(super) fn seed(&mut self, row_id: Uuid, body: &str, at: i64) {
        let receipt = self.deliver(record(row_id, body, at));
        assert_eq!((receipt.pulled, receipt.conflicts), (1, 0), "the seed record is applied");
        assert_eq!(body_of(&self.raw, row_id).as_deref(), Some(body), "the seed row is stored");
    }
}

/// The row's `body`, or `None` when the row is absent.
pub(super) fn body_of(raw: &Arc<dyn Storage>, row_id: Uuid) -> Option<String> {
    let pred = StoragePredicate::Eq(Column::new("items".to_string(), "id".to_string()), TypedValue::Uuid(row_id));
    let rows = raw.row_store().query("items", Some(&pred), &[], None, None).expect("query items");
    match rows.into_iter().next()?.get("body")? {
        TypedValue::Text(s) => Some(s.clone()),
        _ => None,
    }
}

pub(super) fn rows(raw: &Arc<dyn Storage>) -> usize { raw.row_store().count("items", None).expect("count items") }
