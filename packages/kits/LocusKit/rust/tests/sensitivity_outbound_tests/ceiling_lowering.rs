// codechi:test rit
//! The ceiling is lowered before the scan, a failed read withholds, and the row stores read the lowered ceiling.

use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use locus_kit::sensitivity_filtered_storage::SensitivityRetractionError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::test_support::FaultCell;
use persistence_kit::test_support::FaultingStorage;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

// MARK: - Ceiling and reads

#[test]
fn the_ceiling_is_lowered_before_the_scan_and_stays_lowered_when_the_scan_fails() {
    let failure = StorageError::BackendUnavailable { reason: "injected kg_facts read failure".into() };
    for tables in [&["kg_facts"][..], &["drawers", "kg_facts"][..]] {
        let label = format!("tables {tables:?}");
        let f = fixture(None);
        let drawer = Uuid::new_v4();
        store(&f.inner, "drawers", drawer, Some(RESTRICTED));
        let cell = FaultCell::for_table("kg_facts");
        cell.arm(failure.clone());
        let ceiling = SensitivityFilteredStorage::new(Arc::new(FaultingStorage::new(f.storage.clone(), cell.clone())),
                                                      AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
        let _upstream = f.observer.feed("drawers");
        let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
        assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, tables),
                   Err(SensitivityRetractionError::Storage(failure.clone())), "{label}: the scan's error is returned");
        assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Elevated, "{label}: the ceiling stays lowered");
        if tables[0] == "drawers" {
            assert_tombstone(&next(&output, &label), "drawers", drawer, &format!("{label}: the earlier tombstone stays delivered"));
        }
        quiet(&output, &format!("{label}: nothing else"));
    }
}

#[test]
fn a_values_less_update_whose_row_read_fails_is_withheld() {
    let f = fixture(None);
    let (above, after) = (Uuid::new_v4(), Uuid::new_v4());
    store(&f.inner, "drawers", above, Some(RESTRICTED));
    let cell = FaultCell::for_table("drawers");
    let ceiling = SensitivityFilteredStorage::new(Arc::new(FaultingStorage::new(f.storage.clone(), cell.clone())),
                                                  AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
    let upstream = f.observer.feed("drawers");
    let followed = change("drawers", StorageEvent::Insert, after, Some(row(after, Some(0))));
    upstream.send(change("drawers", StorageEvent::Update, above, None)).expect("seed the upstream");
    upstream.send(followed.clone()).expect("seed the upstream");
    drop(upstream);
    cell.arm(StorageError::BackendUnavailable { reason: "injected drawers read failure".into() });
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    let received = drain(&output, "the subscription");
    assert_eq!(received.len(), 1, "the update whose read failed is withheld, neither forwarded nor tombstoned: {received:?}");
    assert_unchanged(&received[0], &followed, "the next event still passes");
}

#[test]
fn the_row_stores_read_the_lowered_ceiling() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    inner.open(&SchemaDeclaration::new("SensitivityOutboundProbe", 1, six_tables())).expect("schema");
    let held = Uuid::new_v4();
    store(&inner, "drawers", held, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(inner.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let early = ceiling.row_store();
    early.insert_sync("drawers", row(Uuid::new_v4(), Some(RESTRICTED))).expect("restricted is admitted under secret");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &[]), Ok(()), "lowered");
    assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Elevated, "the ceiling reads elevated");
    let above = |result: StorageResult<()>, label: &str| match result {
        Err(StorageError::ConstraintViolation { detail }) => {
            assert!(detail.contains("above the sync ceiling"), "{label}: refused as above the ceiling: {detail}");
        }
        other => panic!("{label}: expected the ceiling refusal, got {other:?}"),
    };
    above(early.insert_sync("drawers", row(Uuid::new_v4(), Some(RESTRICTED))).map(|_| ()), "a row store taken before the lower");
    above(ceiling.row_store().insert_sync("drawers", row(Uuid::new_v4(), Some(RESTRICTED))).map(|_| ()), "a row store taken after");
    above(ceiling.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().insert_sync("drawers", row(Uuid::new_v4(), Some(RESTRICTED))).map(|_| ())
    }), "a transaction's row store");
    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(held.to_string()));
    assert_eq!(early.delete_sync("drawers", &predicate), Ok(0), "a tombstone for the held restricted row deletes nothing");
    assert_eq!(inner.row_store().count("drawers", Some(&predicate)), Ok(1), "the held row stays");
}
