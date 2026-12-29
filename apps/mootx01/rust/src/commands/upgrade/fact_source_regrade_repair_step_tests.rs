// codechi:test rit
//! The fact source re-grade repair step on a fixture SQLite estate (never a
//! live one), with a source tightened behind the re-grade's back: an accepted
//! fact is contested and takes the stricter of its own access and the source's
//! on each field; an active fact is raised to the stricter of its
//! own access and the source's, and a stricter field of its own is kept;
//! an active fact carrying a floor recorded whole by an earlier
//! build has it re-derived per field, and no field stays floored; a second
//! run changes nothing.

use super::*;
use locus_kit::adjectives::Trust;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::frames::MutationKind;
use persistence_kit::storage::Storage;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

mod support;
use support::*;

#[test]
fn the_step_repairs_laxer_facts_once_on_a_fixture_estate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    {
        let estate = crate::commands::preference::open_estate(&path).unwrap();
        let frame = locus_kit::frames::CaptureFrame::new("Jacke works at Kohler.", CaptureChannel::Typed, "fixtures",
            locus_kit::estate_types::LatticeAnchor::udc("004"), "fixture", "fixture-model");
        let source = estate.coordinator.capture(&estate.handle, frame, 1_790_000_000_000).unwrap();
        estate.coordinator.mutate_at(&estate.handle, &source.id, MutationKind::CorrectTrust(Trust::Canonical), None, 1_790_000_000_000).unwrap();
        let storage = sqlite(&path);
        locus_kit::schema::open_current(&storage, false).unwrap();
        let drawer = storage.row_store().query("drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(source.id.clone()))), &[], Some(1), None).unwrap();
        let canonical = match drawer[0].get("adjectiveBitmap") {
            Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
            _ => 0,
        };
        let mut fact = locus_kit::kg_fact::KGFact::new(FACT.into(), "Jacke".into(), "works at".into(), "Kohler".into(),
            source.id.clone(), 1_790_000_000_000);
        fact.adjective_bitmap = (canonical & !63) | 3;
        let mut active = locus_kit::kg_fact::KGFact::new(ACTIVE.into(), "Jacke".into(), "lives in".into(), "Lyon".into(),
            source.id.clone(), 1_790_000_000_000);
        active.adjective_bitmap = (canonical & !((63 << 18) | 63)) | (4 << 18);
        {
            use locus_kit::drawer_store::DrawerStore;
            let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path.display().to_string(),
                1_790_000_000_000, None, 5.0).unwrap();
            store.add_kg_fact(&fact).unwrap();
            store.add_kg_fact(&active).unwrap();
            let mut floored = locus_kit::kg_fact::KGFact::new(FLOORED.into(), "Jacke".into(), "knows".into(), "Maya".into(),
                source.id.clone(), 1_790_000_000_000);
            floored.adjective_bitmap = canonical & !63;
            store.add_kg_fact(&floored).unwrap();
        }
        storage.row_store().update("kg_facts",
            std::collections::BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(
                locus_kit::kg_fact::KGFact::ACCESS_FLOOR_RECORDED_FLAG | ((canonical & ((1 << 24) - (1 << 6))) << 12)))]),
            &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(FLOORED.into()))).unwrap();
        let elevated = (canonical & !(63 << 6)) | (16 << 6);
        storage.row_store().update("drawers",
            std::collections::BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(elevated))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(source.id.clone()))).unwrap();
        let trail = storage.audit_log()
            .events_for_row(persistence_kit::row_key_derivation::deterministic_row_key(&source.id)).unwrap();
        assert!(locus_kit::fact_source_regrade::source_access_at(&trail, 1_790_000_000_000, elevated).is_none());
        let _ = storage.close();
    }
    assert_eq!(stored_adjective(&path, FACT) & 63, 3);

    assert!(fact_source_regrade_repair_in(&sqlite(&path), &mint_schema_upgrade_admission(), 1_800_000_000_000).is_ok());
    let after = stored_adjective(&path, FACT);
    assert_eq!(after & 63, 2, "contested");
    assert_eq!(after >> 6 & 63, 16, "the source's elevated sensitivity");
    let active = stored_adjective(&path, ACTIVE);
    assert_eq!(active & 63, 0, "still active");
    assert_eq!(active >> 6 & 63, 16, "raised to the source's elevated sensitivity");
    assert_eq!(active >> 18 & 63, 4, "its own stricter trust kept");
    let floored = stored_adjective(&path, FLOORED);
    assert_eq!(floored >> 6 & 63, 16, "raised to the source's elevated sensitivity");
    let floored_bits = stored_bits(&path, FLOORED, "operationalBitmap");
    assert_eq!(locus_kit::kg_fact::KGFact::access_floor_of(floored_bits), Some(32 << 12),
        "the whole floor re-derived to no field floored");

    assert!(fact_source_regrade_repair_in(&sqlite(&path), &mint_schema_upgrade_admission(), 1_800_000_000_000).is_ok());
    assert_eq!(stored_adjective(&path, FACT), after);
    assert_eq!(stored_adjective(&path, ACTIVE), active);
    assert_eq!(stored_bits(&path, FLOORED, "operationalBitmap"), floored_bits);
}

#[test]
fn the_step_reads_a_floor_against_the_source_at_the_facts_filing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    {
        let estate = crate::commands::preference::open_estate(&path).unwrap();
        let frame = locus_kit::frames::CaptureFrame::new("Jacke works at Kohler.", CaptureChannel::Typed, "fixtures",
            locus_kit::estate_types::LatticeAnchor::udc("004"), "fixture", "fixture-model");
        let source = estate.coordinator.capture(&estate.handle, frame, 1_790_000_000_000).unwrap();
        let storage = sqlite(&path);
        locus_kit::schema::open_current(&storage, false).unwrap();
        let drawer = storage.row_store().query("drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(source.id.clone()))), &[], Some(1), None).unwrap();
        let held = |column: &str| match drawer[0].get(column) {
            Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
            _ => 0,
        };
        let (adjective, operational, provenance) = (held("adjectiveBitmap"), held("operationalBitmap"), held("provenance"));
        assert_eq!(adjective >> 12 & 63, 0, "captured private");
        let filed = storage.audit_log()
            .events_for_row(persistence_kit::row_key_derivation::deterministic_row_key(&source.id)).unwrap()
            .iter().map(|event| event.hlc.physical_time).max().unwrap() + 1_000;
        {
            use locus_kit::drawer_store::DrawerStore;
            let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path.display().to_string(),
                filed, None, 5.0).unwrap();
            let mut fact = locus_kit::kg_fact::KGFact::new(FACT.into(), "Jacke".into(), "works at".into(), "Kohler".into(),
                source.id.clone(), filed);
            fact.adjective_bitmap = adjective & !63;
            store.add_kg_fact(&fact).unwrap();
        }
        let public = (adjective & !(63 << 12)) | (32 << 12);
        storage.row_store().update("drawers",
            std::collections::BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(public))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(source.id.clone()))).unwrap();
        storage.audit_log().append(persistence_kit::AuditEvent {
            event_id: uuid::Uuid::new_v4(),
            estate_uuid: uuid::Uuid::new_v4(),
            row_id: persistence_kit::row_key_derivation::deterministic_row_key(&source.id),
            hlc: substrate_types::hlc::HLC::new(filed + 1_000, 0, 7),
            verb: "mutate".into(),
            before_adjective: Some(adjective),
            before_operational: Some(operational),
            before_provenance: Some(provenance),
            after_adjective: public,
            after_operational: operational,
            after_provenance: provenance,
            before_lattice_anchor: None,
            after_lattice_anchor: 0,
            before_lattice_qid: None,
            after_lattice_qid: 0,
            actor: "fixture".into(),
            reason: None,
        }).unwrap();
        let _ = storage.close();
    }
    assert!(fact_source_regrade_repair_in(&sqlite(&path), &mint_schema_upgrade_admission(), 1_800_000_000_000).is_ok());
    let floored_bits = stored_bits(&path, FACT, "operationalBitmap");
    assert_eq!(locus_kit::kg_fact::KGFact::access_floor_of(floored_bits), Some(32 << 12),
        "filed at its source's access at filing time: no field floored");
    assert!(fact_source_regrade_repair_in(&sqlite(&path), &mint_schema_upgrade_admission(), 1_800_000_000_000).is_ok());
    assert_eq!(stored_bits(&path, FACT, "operationalBitmap"), floored_bits, "a second run writes nothing");
}

#[test]
fn a_failed_repair_transaction_reaches_the_caller_with_its_cause() {
    const SENTINEL: &str = "injected-repair-transaction-fault-7f3a";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    {
        let _estate = crate::commands::preference::open_estate(&path).unwrap();
    }
    let storage = TransactionFaultStorage { inner: sqlite(&path), cause: SENTINEL.to_string() };

    let returned = fact_source_regrade_repair_in(&storage, &mint_schema_upgrade_admission(), 1_800_000_000_000);

    let error = returned.unwrap_err();
    assert!(matches!(&error, locus_kit_schema_migrations::LocusKitSchemaUpgradeError::LocusKit(
        locus_kit::error::LocusKitError::Storage(persistence_kit::StorageError::BackendError { underlying }))
        if underlying == SENTINEL));
    let debug = format!("{error:?}");
    assert!(
        debug.contains(SENTINEL),
        "the seam must hand its caller the typed cause of the failed repair; it returned {debug}"
    );
}
