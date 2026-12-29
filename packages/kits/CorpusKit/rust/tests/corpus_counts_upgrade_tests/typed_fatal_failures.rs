// codechi:test zit
// Past 150 lines: six cases of one rule: each failure in the counts upgrade's inspect or delete is typed fatal and leaves the counts row as it was.
use super::*;

// ─── Tests: typed fatal failures roll back ───────────────────────────────────

/// A read failure while the delete rereads inside its transaction is fatal, names the read
/// phase and the key, and leaves the counts row in place.
#[test]
fn a_read_fault_inside_the_delete_transaction_is_typed_fatal() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("read-fault");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());

    est.probe
        .set_faults(|faults| faults.fail_reads_on = Some(COUNTS.to_string()));
    let result = est.store.delete_retired_legacy_counts();

    expect_fatal_phase(result, "read", RI_ID, RETIRED_VERSION);
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "a failed read deleted the row"
    );
}

/// A delete that fails before it reaches the backend is fatal, names the delete phase and
/// the key, and changes nothing.
#[test]
fn a_delete_fault_is_typed_fatal_and_changes_nothing() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("delete-fault");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    let before = snapshot(&est.base);

    est.probe
        .set_faults(|faults| faults.fail_deletes_on = Some(COUNTS.to_string()));
    let result = est.store.delete_retired_legacy_counts();

    expect_fatal_phase(result, "delete", RI_ID, RETIRED_VERSION);
    assert_eq!(
        snapshot(&est.base),
        before,
        "a failed delete changed stored rows"
    );
}

/// A delete whose affected count is not one is fatal and rolls back. The probe lets the real
/// DELETE run, so the rollback restores a row that really was deleted. Both 0 and 2 are
/// checked, since either means the two-key DELETE did not match exactly one row.
#[test]
fn an_affected_count_that_is_not_one_rolls_back_the_real_delete() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    for reported in [0usize, 2] {
        let est = open_estate("affected");
        seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());

        est.probe
            .set_faults(|faults| faults.counts_delete_reports = Some(reported));
        let result = est.store.delete_retired_legacy_counts();

        expect_fatal_phase(result, "affected", RI_ID, RETIRED_VERSION);
        assert!(
            est.probe
                .accesses()
                .iter()
                .any(|access| access.op == "delete" && access.table == COUNTS),
            "the DELETE must have run before the check rejected it (reported {reported})"
        );
        assert!(
            raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
            "the rollback must restore the row (reported {reported})"
        );
    }
}

/// A read that fails while the delete verifies its own DELETE is fatal and rolls back. The
/// probe lets the real DELETE run first, so the rollback restores the deleted row.
#[test]
fn a_read_failure_while_verifying_the_delete_rolls_back_the_real_delete() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("verify-fault");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());

    est.probe
        .set_faults(|faults| faults.fail_counts_read_after_delete = true);
    let result = est.store.delete_retired_legacy_counts();

    expect_fatal_phase(result, "verify", RI_ID, RETIRED_VERSION);
    assert!(
        est.probe
            .accesses()
            .iter()
            .any(|access| access.op == "delete" && access.table == COUNTS),
        "the DELETE must have run before the verify read failed"
    );
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the rollback did not restore the row"
    );
}

/// A late body error after the owner block returns Ok is fatal and rolls back the real DELETE.
/// No COMMIT I/O failure is simulated.
#[test]
fn a_late_body_failure_rolls_back_the_real_delete() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("late-body-fault");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());

    est.probe.set_faults(|faults| faults.fail_late_body = true);
    let result = est.store.delete_retired_legacy_counts();

    // Production's transaction-level phase label, which the late body error surfaces
    // through; no COMMIT I/O failure is simulated.
    expect_fatal_phase(result, "begin/commit", RI_ID, RETIRED_VERSION);
    assert!(
        est.probe
            .accesses()
            .iter()
            .any(|access| access.op == "delete" && access.table == COUNTS),
        "the DELETE must have run before the late body fault"
    );
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the late-body rollback did not restore the row"
    );
}

/// Without the basis table the required-schema check fails. Inspect and delete both report a
/// typed fatal error naming the table, and delete changes nothing.
#[test]
fn a_missing_basis_table_is_typed_fatal_for_inspect_and_delete() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate_with("no-basis", false);
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());

    match est.store.inspect_retired_legacy_counts() {
        Err(CorpusKitError::StoreUnavailable(message)) => assert!(
            message.contains(BASIS),
            "inspect must name the missing table {BASIS}: {message}"
        ),
        other => panic!("inspect: expected StoreUnavailable naming {BASIS}, got {other:?}"),
    }
    match est.store.delete_retired_legacy_counts() {
        Err(CorpusKitError::StoreUnavailable(message)) => assert!(
            message.contains(BASIS),
            "delete must name the missing table {BASIS}: {message}"
        ),
        other => panic!("delete: expected StoreUnavailable naming {BASIS}, got {other:?}"),
    }
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "a fatal delete dropped the row"
    );
}
