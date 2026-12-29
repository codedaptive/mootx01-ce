// codechi:test rit
//! Pins 9 and 10: kg_facts rows applied by sync, through LocusKit's inbound seam.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::Storage;
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, TempDb, each_store, fact};

/// The kg_facts row as device A's storage holds it, without the generated
/// columns a synced record never carries.
fn synced_fact_row(store: &dyn DrawerStore, id: &str) -> std::collections::BTreeMap<String, persistence_kit::TypedValue> {
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    let mut values = store.storage().expect("storage").row_store()
        .query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into()))),
            &[], Some(1), None).unwrap().remove(0).values;
    values.retain(|key, _| !key.starts_with("g_"));
    values
}

#[test]
fn synced_active_row_arrives_with_the_bit_clear() {
    let db = TempDb::new("sync_active_a");
    let a = SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("sqlite store");
    let axes: i64 = 2 | (1 << 13);
    a.add_kg_fact(&fact("synced", axes)).unwrap();
    a.set_fact_vectors_indexed("synced", true).unwrap();
    let synced = synced_fact_row(&a, "synced");
    for path in ["upsert_sync", "insert_sync"] {
        each_store(&format!("sync_active_{path}"), |b| {
            let seam = InboundSyncStorage::new(b.storage().expect("storage"), crate::support::fixed_clock::fixed_clock());
            if path == "upsert_sync" { seam.row_store().upsert_sync("kg_facts", synced.clone(), &["id".into()]).unwrap(); }
            else { seam.row_store().insert_sync("kg_facts", synced.clone()).unwrap(); }
            let arrived = b.get_kg_fact("synced").unwrap().expect("arrived");
            // Bits 17-36 hold the floor this device records on arrival
            // (`KGFact::ACCESS_FLOOR_MASK`); every other bit is the sender's.
            assert_eq!(arrived.operational_bitmap & !KGFact::ACCESS_FLOOR_MASK, axes, "{path}: bit 14 cleared, the axes kept");
            let owed: Vec<String> = b.fact_vector_debt_batch(10, None).unwrap().into_iter().map(|f| f.id).collect();
            assert_eq!(owed, vec!["synced".to_string()], "{path}: device B owes the vectors");
        });
    }
}

#[test]
fn synced_retired_row_arrives_as_a_holder() {
    let db = TempDb::new("sync_retired_a");
    let a = SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("sqlite store");
    let axes: i64 = 2 | (1 << 13);
    a.add_kg_fact(&fact("retired", axes)).unwrap();
    a.withdraw_kg_fact("retired", "test", None, NOW).unwrap();
    // The sender's value must not decide: A's record carries bit 14 CLEAR.
    a.set_fact_vectors_indexed("retired", false).unwrap();
    let synced = synced_fact_row(&a, "retired");
    each_store("sync_retired_b", |b| {
        // Device B indexed the fact while it was active.
        b.add_kg_fact(&fact("retired", axes)).unwrap();
        b.set_fact_vectors_indexed("retired", true).unwrap();
        assert!(b.retired_fact_vector_holders(10, None).unwrap().is_empty());
        InboundSyncStorage::new(b.storage().expect("storage"), crate::support::fixed_clock::fixed_clock()).row_store()
            .upsert_sync("kg_facts", synced.clone(), &["id".into()]).unwrap();
        let arrived = b.get_kg_fact("retired").unwrap().expect("arrived");
        // The held row's filed-access floor bits (17-36) are this device's
        // (`KGFact::ACCESS_FLOOR_MASK`): the upsert records it, as it is unrecorded.
        assert_eq!(arrived.operational_bitmap & !KGFact::ACCESS_FLOOR_MASK, axes | KGFact::FACT_VECTORS_INDEXED_FLAG,
            "the retired row arrives with bit 14 set and the axes kept");
        assert_ne!(arrived.operational_bitmap & KGFact::ACCESS_FLOOR_RECORDED_FLAG, 0, "the held row's floor recorded");
        // Were the rule to clear bit 14 on every row, this read would be empty.
        assert_eq!(b.retired_fact_vector_holders(10, None).unwrap(), vec!["retired".to_string()]);
        assert_eq!(b.count_fact_vector_debt().unwrap(), 0, "a retired fact is never owed");
    });
}
