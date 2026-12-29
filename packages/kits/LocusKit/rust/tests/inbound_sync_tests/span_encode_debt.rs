// codechi:test rit
//! Bit 27 from a peer leaves span-encode debt here, on both stores.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::inbound_sync::{InboundSyncStorage, DRAWER_MASK};
use persistence_kit::*;

use crate::scratch::ScratchDir;

const NOW: i64 = 1_790_000_000;
const PARENT: &str = "00000000-0000-4000-8000-000000000001";

// Real estates (bit 27 → span-encode debt), both stores.

/// A SQLite drawer store in its own scratch directory. The guard comes first in
/// the tuple, so `let (guard, store) = sqlite_store(..)` binds it first and the
/// store, bound after it, drops first.
fn sqlite_store(label: &str) -> (ScratchDir, SqliteDrawerStore) {
    let scratch = ScratchDir::new("inbound-store");
    let path = scratch.file(&format!("locus_inbound_{label}.sqlite"));
    (scratch, SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("sqlite store"))
}

#[test]
fn a_drawer_arriving_with_the_peers_bit_27_is_owed_span_encoding_here_on_both_paths() {
    // Device A encoded and extracted the drawer: bits 27, 28 and 29 set there.
    let (_da, a) = sqlite_store("a");
    let id = "00000000-0000-4000-8000-0000000000aa";
    a.add_drawer(&Drawer::new(id, "span content that A encoded", PARENT, "bilby", NOW, "test-v1"), NOW).unwrap();
    a.set_span_indexed_at(id, NOW).unwrap();
    a.set_facts_extracted_at(id, NOW).unwrap();
    let storage_a = a.storage().expect("storage");
    let mut synced = storage_a.row_store()
        .query("drawers", Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.into()))), &[], Some(1), None)
        .unwrap().remove(0).values;
    // Generated columns are derived on write; a synced record never carries them.
    synced.retain(|key, _| !key.starts_with("g_"));
    let sent = match synced.get("operationalBitmap") { Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v, other => panic!("{other:?}") };
    assert_ne!(sent & Flags::SPAN_INDEXED, 0, "the peer's record carries bit 27");
    synced.insert("operationalBitmap".into(), TypedValue::Bitmap(sent | DRAWER_MASK));

    for path in ["upsert_sync", "insert_sync"] {
        let (_db, sqlite) = sqlite_store(path);
        let memory = InMemoryDrawerStore::new(NOW, None).expect("in-memory store");
        for b in [&sqlite as &dyn DrawerStore, &memory as &dyn DrawerStore] {
            assert!(b.span_index_debt_batch(10, None).unwrap().is_empty());
            let seam = InboundSyncStorage::new(b.storage().expect("storage"), crate::support::fixed_clock::fixed_clock());
            if path == "upsert_sync" { seam.row_store().upsert_sync("drawers", synced.clone(), &["id".into()]).unwrap(); }
            else { seam.row_store().insert_sync("drawers", synced.clone()).unwrap(); }
            let arrived = b.get_drawer(id).unwrap().expect("arrived");
            assert_eq!(arrived.operational_bitmap & DRAWER_MASK, 0, "{path}: bits 27-29 arrive clear");
            assert_eq!(arrived.operational_bitmap & !DRAWER_MASK, sent & !DRAWER_MASK, "{path}: every other bit kept");
            let owed: Vec<String> = b.span_index_debt_batch(10, None).unwrap().into_iter().map(|d| d.id).collect();
            assert_eq!(owed, vec![id.to_string()], "{path}: the span-encode duty encodes it here");
            assert_eq!(b.count_fact_extraction_debt().unwrap(), 1, "{path}: extraction is owed here");
            // This device encodes it; the same record arriving again keeps that.
            b.set_span_indexed_at(id, NOW).unwrap();
            seam.row_store().upsert_sync("drawers", synced.clone(), &["id".into()]).unwrap();
            assert!(b.span_index_debt_batch(10, None).unwrap().is_empty(), "{path}: same content keeps this device's bit 27");
        }
    }
}
