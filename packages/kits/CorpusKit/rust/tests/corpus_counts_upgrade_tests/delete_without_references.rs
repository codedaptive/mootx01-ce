// codechi:test zit
use super::*;

// ─── Tests: the delete path, behaviour without references ────────────────────

/// Stock RI and LSA frames at the exact retired key, with no references, are WouldDelete
/// on inspect, and inspect deletes nothing.
#[test]
fn stock_retired_generations_without_references_are_would_delete() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let lsa = stock(&vectors, "OwnedRetiredLSA", LSA_ID);
    let est = open_estate("would-delete");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    seed_counts(&est, LSA_ID, RETIRED_VERSION, lsa.counts.clone());

    let report = est.store.inspect_retired_legacy_counts().expect("inspect");

    for (model_id, reason) in [(RI_ID, "StockRetiredRI"), (LSA_ID, "StockRetiredLSA")] {
        let obs = must_find(&report, model_id, RETIRED_VERSION);
        assert_eq!(format!("{:?}", obs.reason), reason, "reason for {model_id}");
        assert_eq!(
            obs.action,
            CorpusCountsUpgradeAction::WouldDelete,
            "action for {model_id}"
        );
        assert_eq!(obs.reference_count, 0);
        assert_eq!(obs.retired_basis_row_count, 0);
    }
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "inspect deleted a row"
    );
    assert!(
        raw_counts_row_present(&est, LSA_ID, RETIRED_VERSION),
        "inspect deleted a row"
    );
}

/// The delete removes the exact two-key counts row and nothing else. Its neighbours at the
/// same provider but another version, the basis row, the vocab row and the v4 term rows
/// all survive, and the store issues exactly one write: the two-key counts DELETE.
#[test]
fn delete_removes_only_the_exact_unreferenced_counts_row() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("delete-exact");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    // The same frame at the current version: a different key, so it must survive.
    seed_counts(&est, RI_ID, CURRENT_VERSION, ri.counts.clone());
    seed_basis_row(&est, RI_ID, RETIRED_VERSION);
    seed_vocab_row(&est, RI_ID, RETIRED_VERSION, "alpha");
    // Bit 0 is random-indexing-v1 in the model registry; the term has a payload for it.
    seed_dictionary_row(&est, 1, "alpha", 1);
    seed_payload_row(&est, 0, 1);
    let before = snapshot(&est.base);

    est.probe.clear_log();
    let report = est
        .store
        .delete_retired_legacy_counts()
        .expect("delete succeeds");

    let obs = must_find(&report, RI_ID, RETIRED_VERSION);
    assert_eq!(obs.action, CorpusCountsUpgradeAction::Deleted);
    assert_eq!(format!("{:?}", obs.reason), "StockRetiredRI");
    assert_eq!(obs.reference_count, 0);
    assert_eq!(
        obs.retired_basis_row_count, 1,
        "the exact-key basis row is counted"
    );

    assert!(
        !raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the exact row survived"
    );
    assert!(
        raw_counts_row_present(&est, RI_ID, CURRENT_VERSION),
        "the current row was deleted"
    );
    assert_eq!(
        snapshot(&est.base),
        without_counts_keys(&before, &[(RI_ID, RETIRED_VERSION)]),
        "only the exact counts row may change"
    );

    let mutations = est.probe.mutations();
    assert_eq!(
        mutations.len(),
        1,
        "exactly one write: the two-key counts DELETE; got {mutations:?}"
    );
    assert_eq!(mutations[0].op, "delete");
    assert_eq!(mutations[0].table, COUNTS);
    assert!(
        mutations[0].detail.contains(RI_ID) && mutations[0].detail.contains(RETIRED_VERSION),
        "the DELETE names the two key columns: {}",
        mutations[0].detail
    );
    assert_integrity(&est.base, "delete-exact");
}

/// A delete of an absent generation is a no-op: no error, no observation for the key, no
/// write, and the stored rows are unchanged.
#[test]
fn retried_delete_of_an_absent_generation_is_a_no_op() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("retry");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    let first = est
        .store
        .delete_retired_legacy_counts()
        .expect("first delete");
    assert_eq!(
        must_find(&first, RI_ID, RETIRED_VERSION).action,
        CorpusCountsUpgradeAction::Deleted
    );
    let after_first = snapshot(&est.base);

    est.probe.clear_log();
    let retry = est
        .store
        .delete_retired_legacy_counts()
        .expect("a retry is not an error");

    assert!(
        find(&retry, RI_ID, RETIRED_VERSION).is_none(),
        "an absent generation has no observation: {retry:?}"
    );
    let mutations = est.probe.mutations();
    assert!(mutations.is_empty(), "the retry wrote: {mutations:?}");
    assert_eq!(
        snapshot(&est.base),
        after_first,
        "the retry changed stored rows"
    );
}
