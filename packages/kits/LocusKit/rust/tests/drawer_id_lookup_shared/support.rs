//! Shared setup for the `drawer_id_lookup_shared` tests.
//!
//! One support file per test folder holds every helper two or more of its test files use,
//! so this file runs past 150 lines.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::kg_fact::KGFact;
use locus_kit::node_store::NodeStore;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use uuid::Uuid;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_700_000_000_000;
/// The stable vector: the lowercase spelling Rust writes, its uppercase twin
/// (Swift), and a second UUID. The caller-supplied mixed-case spelling lives in
/// `drawer_writes.rs`, its one user.
pub(super) const VECTOR_LOWER: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
pub(super) const VECTOR_UPPER: &str = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D";
pub(super) const SECOND_LOWER: &str = "1b2c3d4e-5f6a-4b7c-8d9e-0f1a2b3c4d5e";
pub(super) const SECOND_UPPER: &str = "1B2C3D4E-5F6A-4B7C-8D9E-0F1A2B3C4D5E";

#[derive(Clone, Copy, Debug)]
pub(super) enum Backend {
    InMemory,
    Sqlite,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::InMemory, Backend::Sqlite];

/// Runs one gate's `leg` on InMemory, then on SQLite. A failing leg does not stop
/// the other, so the gate reports the failure of each backend it has, as Swift's
/// parameterised gates run each argument on its own.
pub(super) fn each_backend(gate: &str, leg: impl Fn(Backend)) {
    let failures: Vec<String> = BACKENDS
        .into_iter()
        .filter_map(|backend| {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| leg(backend)));
            outcome.err().map(|panic| panic_text(panic.as_ref()))
        })
        .collect();
    assert!(failures.is_empty(), "{gate}: {} of {} backends failed:\n{}", failures.len(), BACKENDS.len(), failures.join("\n"));
}

pub(super) fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = panic.downcast_ref::<String>() {
        text.clone()
    } else if let Some(text) = panic.downcast_ref::<&str>() {
        text.to_string()
    } else {
        "a backend leg panicked".to_string()
    }
}

/// A store over a fresh backend, the Estate over it (which writes the root
/// node), and one room node that every fixture drawer is filed under.
pub(super) struct Lookup {
    pub(super) estate: Estate,
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) room: String,
    pub(super) _scratch: ScratchDir,
}

pub(super) fn lookup(backend: Backend) -> Lookup {
    let scratch = ScratchDir::new("id-lookup");
    let store: Arc<dyn DrawerStore> = match backend {
        Backend::InMemory => Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory store")),
        Backend::Sqlite => {
            Arc::new(SqliteDrawerStore::from_path(&scratch.file("lookup.sqlite"), NOW, None, 5.0).expect("sqlite store"))
        }
    };
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("estate");
    let storage = store.storage().expect("storage");
    let nodes = NodeStore::new(storage.clone(), None);
    let root = nodes.root_node().expect("root lookup").expect("a root");
    let wing = nodes.create_node("Wing", root.id, NOW).expect("wing");
    let room = nodes.create_node("Room", wing.id, NOW).expect("room");
    Lookup { estate, store, storage, room: room.id.to_string(), _scratch: scratch }
}

/// A drawer filed under the harness room, stored under exactly `id`. Capture
/// writes the id text as given, so a lowercase `id` is the Rust-written spelling.
pub(super) fn plant_with(h: &Lookup, id: &str, content: &str, tier: AdjectiveSensitivity, udc: &str, qid: Option<&str>) {
    let mut drawer = Drawer::new(id, content, h.room.as_str(), "test", NOW, "test-model");
    drawer.adjective_bitmap = tier.raw_value() << 6;
    drawer.udc_code = udc.to_string();
    drawer.wikidata_qid = qid.map(str::to_string);
    h.store.add_drawer(&drawer, NOW).expect("plant drawer");
}

pub(super) fn plant_content(h: &Lookup, id: &str, content: &str) {
    plant_with(h, id, content, AdjectiveSensitivity::Normal, "001", None);
}

pub(super) fn plant(h: &Lookup, id: &str) {
    plant_content(h, id, "note");
}

/// An active tunnel with the given endpoints, filed `at_secs` after the epoch.
pub(super) fn tunnel(
    id: &str, source: Option<&str>, target: Option<&str>, kind: TunnelKind, at_secs: i64, order_key: Option<f64>,
) -> Tunnel {
    let mut t = Tunnel::new(
        id.to_string(), "src".into(), "room-a".into(), "tgt".into(), "room-b".into(), "edge".into(),
        "tunnel-author".into(), NOW + at_secs * 1000,
    );
    t.source_drawer_id = source.map(str::to_string);
    t.target_drawer_id = target.map(str::to_string);
    t.kind = kind;
    t.order_key = order_key;
    t
}

/// A fact with the given source, filed at the epoch.
pub(super) fn kg_fact(id: &str, source: &str) -> KGFact {
    KGFact::new(id.to_string(), "s".into(), "p".into(), "o".into(), source.to_string(), NOW)
}

/// Every row of `table` whose `column` holds one of `spellings`, as stored.
pub(super) fn rows(h: &Lookup, table: &str, column: &str, spellings: &[&str]) -> Vec<BTreeMap<String, TypedValue>> {
    let values = spellings.iter().map(|s| TypedValue::Text(s.to_string())).collect();
    let predicate = StoragePredicate::In(Column::new(table, column), values);
    h.storage
        .row_store()
        .query(table, Some(&predicate), &[], None, None)
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.values)
        .collect()
}

/// The stored row of `id` as a sync record, without its generated columns.
pub(super) fn record(h: &Lookup, table: &str, id: &str) -> BTreeMap<String, TypedValue> {
    let mut values = rows(h, table, "id", &[id]).into_iter().next().unwrap_or_default();
    values.retain(|key, _| !key.starts_with("g_"));
    values
}

/// Rewrites one column of the row whose `id_column` is exactly `id`: how a
/// fixture plants the spelling a writer other than Swift's would have stored.
pub(super) fn set_column(h: &Lookup, table: &str, id_column: &str, id: &str, column: &str, value: TypedValue) {
    let values = BTreeMap::from([(column.to_string(), value)]);
    let predicate = StoragePredicate::Eq(Column::new(table, id_column), TypedValue::Text(id.to_string()));
    h.storage.row_store().update(table, values, &predicate).expect("set column");
}

/// The integer value of a bitmap or int column; zero when absent.
pub(super) fn bits(value: Option<&TypedValue>) -> i64 {
    match value {
        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => *bits,
        _ => 0,
    }
}

/// Deterministic UUID from a short label: the same vectors as Swift's `TestStorage.tid`.
pub(super) fn tid(label: &str) -> String {
    let mut bytes = [0u8; 16];
    let mut h: u64 = 0xcbf29ce484222325;
    for (i, b) in label.bytes().enumerate() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i % 16] ^= (h & 0xff) as u8;
        bytes[(i + 7) % 16] ^= ((h >> 32) & 0xff) as u8;
    }
    #[allow(clippy::needless_range_loop)]
    for i in 0..16 {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i] = bytes[i].wrapping_add((h & 0xff) as u8);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes).to_string()
}

pub(super) fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

pub(super) fn sorted(items: &[&str]) -> Vec<String> {
    let mut out = strings(items);
    out.sort();
    out
}

pub(super) fn drawer_ids(drawers: &[Drawer]) -> Vec<String> {
    drawers.iter().map(|d| d.id.clone()).collect()
}

pub(super) fn tunnel_ids(tunnels: &[Tunnel]) -> Vec<String> {
    tunnels.iter().map(|t| t.id.clone()).collect()
}

/// The drawer-write paths the spelling must reach on the stored row.
#[derive(Clone, Copy, Debug)]
pub(super) enum DrawerWrite {
    SpanIndexed,
    FactsExtracted,
    SscFacts,
    Anomalous,
    Subject,
    Dataset,
}

pub(super) const DRAWER_WRITES: [DrawerWrite; 6] = [
    DrawerWrite::SpanIndexed,
    DrawerWrite::FactsExtracted,
    DrawerWrite::SscFacts,
    DrawerWrite::Anomalous,
    DrawerWrite::Subject,
    DrawerWrite::Dataset,
];

impl DrawerWrite {
    /// Runs the write against `id` and returns the changed-row count; an error counts as none.
    pub(super) fn run(self, h: &Lookup, id: &str) -> usize {
        let changed = match self {
            Self::SpanIndexed => h.store.set_span_indexed_at(id, NOW),
            Self::FactsExtracted => h.store.set_facts_extracted_at(id, NOW),
            Self::SscFacts => h.store.set_ssc_facts(id, Some("facts"), NOW),
            Self::Anomalous => h.store.set_anomalous_flag(id, true, NOW),
            Self::Subject => h.store.set_subject_representation(id, "subject", "v1", NOW, "test", None),
            Self::Dataset => h.estate.patch_dataset_handle_content(id, "edited", NOW).map(|()| 1),
        };
        changed.unwrap_or(0)
    }
}

/// Collects one gate's checks, so each reports on its own and a failing check does not hide the ones after it.
#[derive(Default)]
pub(super) struct Checks(Vec<String>);

impl Checks {
    pub(super) fn check(&mut self, holds: bool, message: String) {
        if !holds {
            self.0.push(message);
        }
    }

    pub(super) fn finish(self, gate: &str) {
        assert!(self.0.is_empty(), "{gate}: {} checks failed:\n{}", self.0.len(), self.0.join("\n"));
    }
}

/// The value of `id` as a native UUID, as a TypedValue::Uuid.
pub(super) fn native(id: &str) -> TypedValue {
    TypedValue::Uuid(Uuid::parse_str(id).expect("the vector is a UUID"))
}

/// The operational bitmap of the drawer row stored under exactly the text `id`, zero when absent.
pub(super) fn operational(h: &Lookup, id: &str) -> i64 {
    bits(rows(h, "drawers", "id", &[id]).first().and_then(|row| row.get("operationalBitmap")))
}

pub(super) const UPPER_BODY: &str = "upper body";
pub(super) const LOWER_BODY: &str = "lower body";
pub(super) const UPPER_UDC: &str = "001";
pub(super) const LOWER_UDC: &str = "002";

/// The uppercase drawer as a TEXT copy: its body, UDC subject code and sensitivity tier mark it.
pub(super) fn plant_upper_text(h: &Lookup) {
    plant_with(h, VECTOR_UPPER, UPPER_BODY, AdjectiveSensitivity::Restricted, UPPER_UDC, None);
}

/// The uppercase drawer stored as a native UUID, converted from its TEXT copy.
pub(super) fn plant_native_upper(h: &Lookup) {
    plant_upper_text(h);
    set_column(h, "drawers", "id", VECTOR_UPPER, "id", native(VECTOR_UPPER));
}

/// The lowercase drawer as a TEXT copy, distinct from the uppercase copy in body, UDC code and tier.
pub(super) fn plant_lower_text(h: &Lookup) {
    plant_with(h, VECTOR_LOWER, LOWER_BODY, AdjectiveSensitivity::Normal, LOWER_UDC, None);
}

/// A harness with the uppercase drawer stored as a native UUID beside its lowercase TEXT copy. `upper_first`
/// sets which copy is inserted first, so the physical order does not decide the result.
pub(super) fn native_pair(upper_first: bool) -> Lookup {
    let h = lookup(Backend::InMemory);
    if upper_first {
        plant_native_upper(&h);
        plant_lower_text(&h);
    } else {
        plant_lower_text(&h);
        plant_native_upper(&h);
    }
    h
}
