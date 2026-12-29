use std::collections::BTreeMap;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use locus_kit::{drawer::Drawer, drawer_store::DrawerStore, inbound_sync::InboundSyncStorage, kg_fact::KGFact};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use uuid::Uuid;
use substrate_types::hlc::HLC;
use substrate_types::RowState;
use crate::regrade_clock_fixture::{Fixture, NOW};

#[test]
fn seam_and_backfill_audit_events_share_the_store_clock() {
    let mut failed = Vec::new();
    for case in ["seam", "accepted_backfill", "erase", "arrival"] {
        let result = std::panic::catch_unwind(|| {
            let fixture = Fixture::new(case);
            let before = fixture.store.audit_events(None, 100).unwrap();
            assert!(fixture.rows("erasure_ledger").is_empty(), "{case}: ledger initially empty");
            let d1 = fixture.store.draw_audit_stamp(NOW).unwrap();
            fixture.run(case).unwrap();
            let d2 = fixture.store.draw_audit_stamp(if case == "erase" { d1.physical_time + 1 } else { NOW }).unwrap();
            let stamps = if case == "erase" {
                let ledger = fixture.rows("erasure_ledger");
                assert_eq!(ledger.len(), 1, "{case}: one ledger row");
                assert_eq!(ledger[0].get("drawer_id"), Some(&TypedValue::Text(fixture.source_id.clone())));
                match ledger[0].get("erased_hlc") {
                    Some(TypedValue::Hlc(stamp)) => vec![*stamp],
                    other => panic!("{case}: unreadable ledger stamp {other:?}"),
                }
            } else {
                let after = fixture.store.audit_events(None, 100).unwrap();
                let appended: Vec<_> = after.iter()
                    .filter(|event| !before.iter().any(|old| old.event_id == event.event_id))
                    .map(|event| event.hlc).collect();
                assert!(!appended.is_empty(), "{case}: no audit events appended");
                if case == "arrival" {
                    let fact = fixture.row("kg_facts", &fixture.arrival_id);
                    match fact.get("adjectiveBitmap") {
                        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) =>
                            assert_eq!(bits & 63, RowState::Contested as i64, "{case}: fact filed contested"),
                        other => panic!("{case}: unreadable fact bitmap {other:?}"),
                    }
                }
                appended
            };
            // The ledger stores HLCs in SQLite's packed 8-byte form.
            let (lower, upper) = if case == "erase" {
                (HLC::from_packed(d1.packed()), HLC::from_packed(d2.packed()))
            } else { (d1, d2) };
            for stamp in stamps {
                assert_eq!(stamp.node_id, lower.node_id, "{case}: stamp node");
                assert!(lower < stamp && stamp < upper, "{case}: stamp {stamp:?} not between {lower:?} and {upper:?}");
            }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn peer_erase_ledger_uses_provider_instant() {
    let f = Fixture::new("erase");
    let mut row = f.row("drawers", &f.source_id);
    row.retain(|key, _| !key.starts_with("g_"));
    row.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW));
    let seam = InboundSyncStorage::new(f.storage.clone(), Arc::new(|| 4_102_444_800_000));
    seam.row_store().upsert_sync("drawers", row, &["id".into()]).unwrap();
    let ledger = f.rows("erasure_ledger");
    assert_eq!(ledger.len(), 1);
    assert_eq!(ledger[0].get("drawer_id"), Some(&TypedValue::Text(f.source_id.clone())));
    match ledger[0].get("erased_hlc") {
        Some(TypedValue::Hlc(stamp)) => assert_eq!(stamp.physical_time, 803_909_916_672),
        other => panic!("unreadable ledger stamp {other:?}"),
    }
}

#[test]
fn source_regrade_reads_provider_once_for_multiple_events() {
    let f = Fixture::new("seam");
    let first = f.row("kg_facts", &f.fact_id);
    let bits = match first.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        other => panic!("unreadable fact bitmap {other:?}"),
    };
    let mut second = KGFact::new(Uuid::new_v4().to_string(), "s2".into(), "p".into(), "o".into(), f.source_id.clone(), NOW);
    second.adjective_bitmap = bits;
    f.store.add_kg_fact(&second).unwrap();
    let before = f.store.audit_events(None, 100).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let seam = InboundSyncStorage::new(f.storage.clone(), Arc::new(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        4_102_444_800_000
    }));
    seam.row_store().upsert_sync("drawers", f.regrade_row(), &["id".into()]).unwrap();
    let after = f.store.audit_events(None, 100).unwrap();
    let appended: Vec<_> = after.iter().filter(|event| !before.iter().any(|old| old.event_id == event.event_id)).collect();
    assert!(appended.len() >= 2);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    for event in appended { assert_eq!(event.hlc.physical_time, 4_102_444_800_000); }
}

#[test]
fn drawers_delete_reads_provider_once_for_multiple_ledger_entries() {
    let f = Fixture::new("seam");
    let ids = [Uuid::new_v4().to_string(), Uuid::new_v4().to_string()];
    for id in &ids {
        let mut drawer = Drawer::new(id, "gone", &Uuid::new_v4().to_string(), "test", NOW, "test-v1");
        drawer.udc_code = "001".into();
        f.store.add_drawer(&drawer, NOW).unwrap();
        f.storage.row_store().update("drawers", BTreeMap::from([("tombstonedAt".into(), TypedValue::Timestamp(NOW))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone()))).unwrap();
    }
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let seam = InboundSyncStorage::new(f.storage.clone(), Arc::new(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        4_102_444_800_000
    }));
    let predicate = StoragePredicate::In(Column::new("drawers", "id"), ids.iter().cloned().map(TypedValue::Text).collect());
    assert_eq!(seam.row_store().delete_sync("drawers", &predicate).unwrap(), 2);
    let ledger = f.rows("erasure_ledger");
    assert_eq!(ledger.len(), 2);
    for id in &ids {
        let entry = ledger.iter().find(|row| row.get("drawer_id") == Some(&TypedValue::Text(id.clone()))).unwrap();
        match entry.get("erased_hlc") {
            Some(TypedValue::Hlc(stamp)) => assert_eq!(stamp.physical_time, 803_909_916_672),
            other => panic!("unreadable ledger stamp {other:?}"),
        }
    }
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn forwarded_fact_write_and_delete_do_not_read_provider() {
    let f = Fixture::new("seam");
    let mut row = f.row("kg_facts", &f.fact_id);
    row.retain(|key, _| !key.starts_with("g_"));
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let seam = InboundSyncStorage::new(f.storage.clone(), Arc::new(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        4_102_444_800_000
    }));
    seam.row_store().upsert_sync("kg_facts", row, &["id".into()]).unwrap();
    assert_eq!(count.load(Ordering::SeqCst), 0);
    let predicate = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(f.fact_id.clone()));
    assert_eq!(seam.row_store().delete_sync("kg_facts", &predicate).unwrap(), 1);
    assert!(f.storage.row_store().query("kg_facts", Some(&predicate), &[], None, None).unwrap().is_empty());
    assert_eq!(count.load(Ordering::SeqCst), 0);
}
