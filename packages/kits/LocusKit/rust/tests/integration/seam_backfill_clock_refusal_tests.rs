use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::inbound_sync::CLOCK_EXHAUSTED_REFUSAL;
use persistence_kit::StorageError;
use substrate_types::hlc::HLCGenerator;

use crate::regrade_clock_fixture::{Fixture, NOW};

#[test]
fn exhausted_clock_refuses_seam_and_backfill_without_writing() {
    let mut failed = Vec::new();
    for case in ["seam", "accepted_backfill", "earlier_store", "erase", "arrival"] {
        let result = std::panic::catch_unwind(|| {
            let fixture = Fixture::new(case);
            let before_drawer = fixture.row("drawers", &fixture.source_id);
            let before_facts = fixture.rows("kg_facts");
            let before_ledger = fixture.rows("erasure_ledger");
            assert!(before_ledger.is_empty(), "{case}: ledger initially empty");
            let audit_count = fixture.store.audit_events(None, 100).unwrap().len();
            let _holder = SqliteDrawerStore::from_path(&fixture.scratch.file("estate.sqlite"), NOW,
                Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX)), 5.0).unwrap();
            if case == "earlier_store" {
                assert_eq!(fixture.store.draw_audit_stamp(NOW), Err(LocusKitError::HlcCounterExhausted), "{case}");
            } else {
                match fixture.run(case) {
                    Err(LocusKitError::Storage(StorageError::ConstraintViolation { detail })) => assert_eq!(detail, CLOCK_EXHAUSTED_REFUSAL, "{case}"),
                    other => panic!("{case}: expected clock exhaustion refusal, got {other:?}"),
                }
            }
            assert_eq!(fixture.row("drawers", &fixture.source_id), before_drawer, "{case}: drawer unchanged");
            assert_eq!(fixture.rows("kg_facts"), before_facts, "{case}: facts unchanged");
            assert_eq!(fixture.rows("erasure_ledger"), before_ledger, "{case}: ledger unchanged");
            assert_eq!(fixture.store.audit_events(None, 100).unwrap().len(), audit_count, "{case}: no audit event");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
