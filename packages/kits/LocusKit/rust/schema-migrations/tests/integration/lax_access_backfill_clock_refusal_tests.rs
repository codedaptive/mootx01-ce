use crate::lax_access_fixture::{estate, snapshot, write_bitmap};
use crate::lax_access_fixture::NOW;
use locus_kit::error::LocusKitError;
use locus_kit_schema_migrations::LocusKitSchemaUpgradeError;
use locus_kit_schema_migrations::repair_locus_kit_access_fields;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::fact_source_regrade::{backfill_lax, recording_floor};
use locus_kit::frames::CaptureFrame;
use locus_kit::inbound_sync::CLOCK_EXHAUSTED_REFUSAL;
use locus_kit::kg_fact::KGFact;
use persistence_kit::{StorageError, TypedValue};
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

#[test]
fn lax_backfill_refuses_exhausted_clock_and_rolls_back() {
    let mut failed = Vec::new();
    for (case, count, logical) in [("exhausted", 1, i32::MAX), ("one_left", 2, i32::MAX - 1)] {
        if std::panic::catch_unwind(|| {
            let (scratch, store, estate, storage) = estate();
            for _ in 0..count {
                let mut fact = KGFact::new(Uuid::new_v4().to_string(), "s".into(), "p".into(), "o".into(), "".into(), NOW);
                fact.adjective_bitmap = 16 << 6;
                fact.operational_bitmap = recording_floor(0, fact.adjective_bitmap) & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG;
                estate.add_kg_fact(&fact).unwrap();
                write_bitmap(storage.as_ref(), "kg_facts", &fact.id, "operationalBitmap", fact.operational_bitmap);
            }
            let before_facts = snapshot(storage.as_ref(), "kg_facts");
            assert_eq!(before_facts.len(), count, "{case}: planted facts");
            for fact in &before_facts {
                assert_eq!(fact.get("sourceDrawerID"), Some(&TypedValue::Text(String::new())), "{case}");
                assert_eq!(fact.get("adjectiveBitmap"), Some(&TypedValue::Bitmap(16 << 6)), "{case}: active");
                let whole = recording_floor(0, 16 << 6) & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG;
                assert_eq!(fact.get("operationalBitmap"), Some(&TypedValue::Bitmap(whole)), "{case}");
            }
            let audit_count = store.audit_events(None, 100).unwrap().len();
            let _holder = SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), NOW,
                Some(HLCGenerator::with_state(1, i64::MAX, logical)), 5.0).unwrap();
            match backfill_lax(storage.as_ref(), NOW) {
                Err(LocusKitError::Storage(StorageError::ConstraintViolation { detail })) => assert_eq!(detail, CLOCK_EXHAUSTED_REFUSAL, "{case}"),
                other => panic!("{case}: expected clock exhaustion refusal, got {other:?}"),
            }
            assert_eq!(snapshot(storage.as_ref(), "kg_facts"), before_facts, "{case}: facts unchanged");
            assert_eq!(store.audit_events(None, 100).unwrap().len(), audit_count, "{case}: audit unchanged");
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn access_backfill_refuses_exhausted_clock_and_rolls_back() {
    let mut failed = Vec::new();
    for (case, fact_count, logical) in [("exhausted", 0, i32::MAX), ("one_left", 1, i32::MAX - 1)] {
        if std::panic::catch_unwind(|| {
            let (scratch, store, estate, storage) = estate();
            let drawer = estate.capture(CaptureFrame::new("source", CaptureChannel::Typed, "test",
                LatticeAnchor::udc("004"), "test-agent", "test-v1"), NOW).unwrap();
            write_bitmap(storage.as_ref(), "drawers", &drawer.id, "adjectiveBitmap",
                (drawer.adjective_bitmap & !(63 << 6)) | (8 << 6));
            for _ in 0..fact_count {
                let fact = KGFact::new(Uuid::new_v4().to_string(), "s".into(), "p".into(), "o".into(), "".into(), NOW);
                estate.add_kg_fact(&fact).unwrap();
                write_bitmap(storage.as_ref(), "kg_facts", &fact.id, "adjectiveBitmap", 8 << 6);
            }
            let before_drawers = snapshot(storage.as_ref(), "drawers");
            let before_facts = snapshot(storage.as_ref(), "kg_facts");
            assert_eq!(before_drawers.len(), 1, "{case}: planted drawer");
            assert_eq!(before_facts.len(), fact_count, "{case}: planted facts");
            for fact in &before_facts {
                assert_eq!(fact.get("adjectiveBitmap"), Some(&TypedValue::Bitmap(8 << 6)), "{case}: undeclared fact sensitivity");
            }
            for drawer in &before_drawers {
                let prior = match drawer.get("adjectiveBitmap") {
                    Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => *bits,
                    other => panic!("{case}: missing adjective bitmap: {other:?}"),
                };
                assert_eq!((prior >> 6) & 63, 8, "{case}: undeclared sensitivity");
            }
            let audit_count = store.audit_events(None, 100).unwrap().len();
            let _holder = SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), NOW,
                Some(HLCGenerator::with_state(1, i64::MAX, logical)), 5.0).unwrap();
            match repair_locus_kit_access_fields(storage.as_ref(), Some(&mint_schema_upgrade_admission()), NOW) {
                Err(LocusKitSchemaUpgradeError::LocusKit(LocusKitError::Storage(StorageError::ConstraintViolation { detail }))) => assert_eq!(detail, CLOCK_EXHAUSTED_REFUSAL, "{case}"),
                other => panic!("{case}: expected clock exhaustion refusal, got {other:?}"),
            }
            assert_eq!(snapshot(storage.as_ref(), "drawers"), before_drawers, "{case}: drawers unchanged");
            assert_eq!(snapshot(storage.as_ref(), "kg_facts"), before_facts, "{case}: facts unchanged");
            assert_eq!(store.audit_events(None, 100).unwrap().len(), audit_count, "{case}: audit unchanged");
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
