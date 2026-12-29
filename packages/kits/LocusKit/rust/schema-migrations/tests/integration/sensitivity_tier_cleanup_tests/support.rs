use std::collections::BTreeMap;
use std::sync::Arc;
use crate::scratch::ScratchDir;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;


pub(super) const NOW_MS: i64 = 1_790_000_000_000;

pub(super) fn adjective_at(state: i64, trust: i64) -> i64 {
    state | trust << 18
}

pub(super) type Snapshot = BTreeMap<String, BTreeMap<String, TypedValue>>;

pub(super) struct RepairEstate {
    pub(super) estate: Estate,
    pub(super) storage: Arc<dyn Storage>,
    _scratch: ScratchDir,
}

pub(super) fn repair_estate() -> RepairEstate {
    let scratch = ScratchDir::new("tier-cleanup");
    let path = scratch.file("tier-cleanup.sqlite");
    let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW_MS, None, 5.0).expect("sqlite store"));
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None).expect("estate");
    let storage = store.storage().expect("storage");
    RepairEstate { estate, storage, _scratch: scratch }
}

pub(super) fn file_drawer(f: &RepairEstate, content: &str) -> Drawer {
    f.estate.capture(CaptureFrame::new(content, CaptureChannel::Typed, "tier-cleanup",
        LatticeAnchor::udc("004"), "test-agent", "test-v1"), NOW_MS).expect("capture")
}

pub(super) fn file_fact(f: &RepairEstate, id: &str, source: &Drawer) {
    let mut fact = KGFact::new(id.into(), "Maya".into(), "lives in".into(), "Lyon".into(), source.id.clone(), NOW_MS);
    fact.adjective_bitmap = source.adjective_bitmap & !63;
    f.estate.add_kg_fact(&fact).expect("file fact");
}

pub(super) fn write_adjective(storage: &dyn Storage, table: &str, id: &str, adjective: i64) {
    storage.row_store().update(table,
        BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective))]),
        &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))).expect("write adjective");
}

pub(super) fn snapshot(storage: &dyn Storage, table: &str) -> Snapshot {
    storage.row_store().query(table, None, &[], None, None).expect("query").into_iter()
        .map(|row| (id_of(&row.values), row.values))
        .collect()
}

fn id_of(values: &BTreeMap<String, TypedValue>) -> String {
    match values.get("id") {
        Some(TypedValue::Text(id)) => id.clone(),
        other => panic!("a row without a text id: {other:?}"),
    }
}

pub(super) fn adjective_of(values: &BTreeMap<String, TypedValue>) -> i64 {
    match values.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => *bits,
        other => panic!("a row without an adjective bitmap: {other:?}"),
    }
}

pub(super) fn assert_only_rewritten(before: &Snapshot, after: &Snapshot, rewritten: &[&str]) {
    assert_eq!(after.keys().collect::<Vec<_>>(), before.keys().collect::<Vec<_>>(), "no row added or removed");
    for (id, row) in before {
        if !rewritten.contains(&id.as_str()) {
            assert_eq!(after.get(id), Some(row), "row {id} is not rewritten");
        }
    }
}
