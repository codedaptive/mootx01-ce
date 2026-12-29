// codechi:test rit
use super::*;

/// A reference that arrives between inspect and delete keeps the row: the delete rereads
/// the references inside its transaction, so the earlier WouldDelete is not trusted.
#[test]
fn a_reference_added_after_inspect_keeps_the_row_at_delete() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("late-reference");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    let inspected = est.store.inspect_retired_legacy_counts().expect("inspect");
    assert_eq!(
        must_find(&inspected, RI_ID, RETIRED_VERSION).action,
        CorpusCountsUpgradeAction::WouldDelete
    );

    seed_reference(&est, RI_ID, RETIRED_VERSION, "late-doc");
    est.probe.clear_log();
    let report = est.store.delete_retired_legacy_counts().expect("delete");

    let obs = must_find(&report, RI_ID, RETIRED_VERSION);
    assert_eq!(format!("{:?}", obs.classification), "Mixed");
    assert_eq!(format!("{:?}", obs.reason), "ReferencesPresent");
    assert_eq!(obs.action, CorpusCountsUpgradeAction::Unchanged);
    assert_eq!(obs.reference_count, 1);
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the counts row was deleted"
    );
    assert!(
        est.probe.mutations().is_empty(),
        "the delete wrote: {:?}",
        est.probe.mutations()
    );
}

/// A row replaced between inspect and delete is reclassified inside the transaction. The
/// replacement is a Preserved frame under the same key, so the delete must keep it, and
/// its classification must match what a fresh estate says the same bytes are.
#[test]
fn a_row_replaced_after_inspect_is_reclassified_inside_the_transaction() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let replacement = first_preserved(&vectors);
    let est = open_estate("replaced");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    let inspected = est.store.inspect_retired_legacy_counts().expect("inspect");
    assert_eq!(
        must_find(&inspected, RI_ID, RETIRED_VERSION).action,
        CorpusCountsUpgradeAction::WouldDelete
    );

    seed_counts(&est, RI_ID, RETIRED_VERSION, replacement.counts.clone());
    let expected = fresh_classification(RI_ID, RETIRED_VERSION, &replacement.counts);
    assert!(
        expected.starts_with("Preserved/"),
        "the replacement must classify as Preserved on a fresh estate, got {expected}"
    );

    est.probe.clear_log();
    let report = est.store.delete_retired_legacy_counts().expect("delete");

    let obs = must_find(&report, RI_ID, RETIRED_VERSION);
    assert_eq!(
        format!("{:?}/{:?}", obs.classification, obs.reason),
        expected,
        "the delete must classify the replacement as a fresh estate does"
    );
    assert_eq!(obs.action, CorpusCountsUpgradeAction::Unchanged);
    assert_eq!(
        stored_counts(&est, RI_ID, RETIRED_VERSION),
        Some(replacement.counts.clone()),
        "the replacement bytes must survive"
    );
    assert!(
        est.probe.mutations().is_empty(),
        "the delete wrote: {:?}",
        est.probe.mutations()
    );
}

/// SPEC:1734; Swift `absenceCheckFailureIsFatal`.
#[test]
fn absence_check_failure_is_fatal() {
    let vectors = load_vectors();
    let est = open_estate("row-remains");
    seed_counts(&est, RI_ID, RETIRED_VERSION, stock(&vectors, "OwnedRetiredRI", RI_ID).counts.clone());
    let before = snapshot(&est.base);
    est.probe.set_faults(|faults| faults.counts_delete_leaves_row = true);
    match est.store.delete_retired_legacy_counts() {
        Err(CorpusKitError::StoreUnavailable(message)) => {
            assert!(message.contains("verify") && message.contains("counts row remains"), "{message}");
            assert!(message.contains(RI_ID) && message.contains(RETIRED_VERSION), "{message}");
        }
        other => panic!("expected fatal verification error, got {other:?}"),
    }
    assert_eq!(snapshot(&est.base), before);
}

/// SPEC:1734; Swift `missingCountsSchemaIsStoreUnavailable`.
#[test]
fn missing_counts_schema_is_store_unavailable() {
    for missing in [COUNTS, REFERENCES] {
        let vectors = load_vectors();
        let est = open_estate("missing-required-table");
        seed_counts(&est, RI_ID, RETIRED_VERSION, stock(&vectors, "OwnedRetiredRI", RI_ID).counts.clone());
        seed_basis_row(&est, RI_ID, RETIRED_VERSION);
        let connection = persistence_kit::sqlite_open_v2(&est.path, rusqlite::OpenFlags::default())
            .expect("raw SQLite connection").expect("open raw connection");
        connection.execute(&format!("DROP TABLE {missing}"), []).expect("drop table");
        let remaining: Vec<_> = ALL_TABLES.into_iter().filter(|table| *table != missing).collect();
        let read_remaining = || -> Vec<_> {
            remaining.iter().map(|table| {
                (*table, est.base.row_store().query(table, None, &[], None, None)
                    .expect("snapshot").into_iter().map(|row| row.values).collect::<Vec<_>>())
            }).collect()
        };
        let before = read_remaining();
        est.probe.clear_log();
        for result in [est.store.inspect_retired_legacy_counts(), est.store.delete_retired_legacy_counts()] {
            assert!(matches!(&result, Err(CorpusKitError::StoreUnavailable(_))), "missing {missing}: {result:?}");
        }
        assert!(est.probe.mutations().is_empty());
        assert_eq!(read_remaining(), before, "missing {missing}");
    }
}

/// SPEC:1734; Swift `readFailureDuringInspectIsStoreUnavailable`.
#[test]
fn read_failure_during_inspect_is_store_unavailable() {
    let vectors = load_vectors();
    let est = open_estate("inspect-read-fault");
    seed_counts(&est, RI_ID, RETIRED_VERSION, stock(&vectors, "OwnedRetiredRI", RI_ID).counts.clone());
    let before = snapshot(&est.base);
    est.probe.clear_log();
    est.probe.set_faults(|faults| faults.fail_reads_on = Some(COUNTS.to_string()));
    match est.store.inspect_retired_legacy_counts() {
        Err(CorpusKitError::StoreUnavailable(message)) => {
            assert!(message.contains("read") && message.contains("all generations"), "{message}");
        }
        other => panic!("expected StoreUnavailable, got {other:?}"),
    }
    assert!(est.probe.mutations().is_empty());
    assert_eq!(snapshot(&est.base), before);
}
