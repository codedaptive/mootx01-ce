// codechi:test rit
// Past 150 lines: the five cases of one gate, references at the exact key keep the counts row, including raw counting of undecodable reference fields.
use super::*;

// ─── Tests: references gate the delete ───────────────────────────────────────

/// A reference at the exact key makes the row Mixed with ReferencesPresent. The count is
/// reported, nothing fails, and both the counts row and its references survive. Inspect
/// and delete write nothing.
#[test]
fn delete_keeps_a_referenced_generation_and_its_references() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("referenced");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    seed_reference(&est, RI_ID, RETIRED_VERSION, "doc-1");
    seed_reference(&est, RI_ID, RETIRED_VERSION, "doc-2");
    let before = snapshot(&est.base);

    est.probe.clear_log();
    let inspected = est.store.inspect_retired_legacy_counts().expect("inspect");
    let report = est
        .store
        .delete_retired_legacy_counts()
        .expect("a referenced generation is not an error");

    for result in [&inspected, &report] {
        let obs = must_find(result, RI_ID, RETIRED_VERSION);
        assert_eq!(format!("{:?}", obs.classification), "Mixed");
        assert_eq!(format!("{:?}", obs.reason), "ReferencesPresent");
        assert_eq!(obs.action, CorpusCountsUpgradeAction::Unchanged);
        assert_eq!(obs.reference_count, 2);
    }
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the counts row was deleted"
    );
    assert_eq!(
        raw_count(&est, REFERENCES),
        2,
        "a reference row was deleted"
    );
    assert_eq!(
        snapshot(&est.base),
        before,
        "a referenced generation changed stored rows"
    );
    let mutations = est.probe.mutations();
    assert!(
        mutations.is_empty(),
        "inspect or delete wrote: {mutations:?}"
    );
}

/// Reference rows whose non-key fields do not decode are still counted raw. The owner's
/// decoding path would drop them and read zero references, which would delete a generation
/// that still has pending work. Each corruption is one column of one row.
#[test]
fn undecodable_reference_fields_still_count_toward_the_gate() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("undecodable");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    for content_id in ["ref-timestamp", "ref-revision", "ref-digest", "ref-ext"] {
        seed_reference(&est, RI_ID, RETIRED_VERSION, content_id);
    }
    corrupt_reference(
        &est,
        "ref-timestamp",
        "updated_at",
        rusqlite::types::Value::Text("not-a-timestamp".into()),
    );
    corrupt_reference(
        &est,
        "ref-revision",
        "revision",
        rusqlite::types::Value::Text("x".into()),
    );
    corrupt_reference(
        &est,
        "ref-digest",
        "digest",
        rusqlite::types::Value::Blob(vec![0x01, 0x02]),
    );
    corrupt_reference(
        &est,
        "ref-ext",
        "ext",
        rusqlite::types::Value::Blob(vec![0xff]),
    );
    assert_eq!(
        raw_count(&est, REFERENCES),
        4,
        "all four reference rows exist"
    );

    est.probe.clear_log();
    let inspected = est
        .store
        .inspect_retired_legacy_counts()
        .expect("inspect must not fail on an undecodable reference row");
    let report = est
        .store
        .delete_retired_legacy_counts()
        .expect("delete must not fail on an undecodable reference row");

    for result in [&inspected, &report] {
        let obs = must_find(result, RI_ID, RETIRED_VERSION);
        assert_eq!(
            obs.reference_count, 4,
            "every reference row counts, decodable or not"
        );
        assert_eq!(format!("{:?}", obs.reason), "ReferencesPresent");
        assert_eq!(obs.action, CorpusCountsUpgradeAction::Unchanged);
    }
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the counts row was deleted"
    );
    assert_eq!(
        raw_count(&est, REFERENCES),
        4,
        "a reference row was deleted"
    );
    assert!(
        est.probe.mutations().is_empty(),
        "the gate wrote: {:?}",
        est.probe.mutations()
    );
}

/// Counts metadata is not ownership evidence. With cache both off and on, the
/// inspector must project raw ownership fields without decoding a corrupt date.
#[test]
fn cache_enabled_inspection_uses_raw_projection() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    for cache in [false, true] {
        let est = open_estate_with_cache("raw-counts-metadata", true, cache);
        seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
        let connection = persistence_kit::sqlite_open_v2(&est.path, rusqlite::OpenFlags::default())
            .expect("raw connection")
            .expect("SQLite open");
        connection.execute(
            "UPDATE corpus_provider_counts SET updated_at = ?1 WHERE model_id = ?2 AND model_version = ?3",
            rusqlite::params!["not-a-timestamp", RI_ID, RETIRED_VERSION],
        ).expect("poison non-ownership metadata");
        est.probe.clear_log();
        let inspection = est
            .store
            .inspect_retired_legacy_counts()
            .unwrap_or_else(|e| panic!("raw inspection with cache={cache}: {e}"));
        let obs = must_find(&inspection, RI_ID, RETIRED_VERSION);
        assert_eq!(obs.action, CorpusCountsUpgradeAction::WouldDelete);
        assert!(est.probe.mutations().is_empty());
        let unchanged: (String, Vec<u8>) = connection.query_row(
            "SELECT updated_at, counts FROM corpus_provider_counts WHERE model_id = ?1 AND model_version = ?2",
            rusqlite::params![RI_ID, RETIRED_VERSION],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).expect("raw preserved row");
        assert_eq!(unchanged, ("not-a-timestamp".into(), ri.counts.clone()));
        let deletion = est
            .store
            .delete_retired_legacy_counts()
            .expect("raw delete");
        assert_eq!(
            must_find(&deletion, RI_ID, RETIRED_VERSION).action,
            CorpusCountsUpgradeAction::Deleted
        );
        assert!(!raw_counts_row_present(&est, RI_ID, RETIRED_VERSION));
    }
}

/// An undecodable timestamp is the case the shared runner cannot read: its strict query
/// refuses the row. The delete still gates the row on the raw count. The runner's refusal
/// is the expected integrity outcome for this state, so it is asserted, not skipped.
#[test]
fn undecodable_timestamp_gates_the_delete_and_the_runner_fails_explicitly() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("invalid-nonkey");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    seed_reference(&est, RI_ID, RETIRED_VERSION, "ref-timestamp");
    corrupt_reference(
        &est,
        "ref-timestamp",
        "updated_at",
        rusqlite::types::Value::Text("not-a-timestamp".into()),
    );

    est.probe.clear_log();
    let inspected = est.store.inspect_retired_legacy_counts().expect("inspect");
    let report = est.store.delete_retired_legacy_counts().expect("delete");

    for result in [&inspected, &report] {
        let obs = must_find(result, RI_ID, RETIRED_VERSION);
        assert_eq!(obs.reference_count, 1, "the undecodable row is counted");
        assert_eq!(format!("{:?}", obs.reason), "ReferencesPresent");
        assert_eq!(obs.action, CorpusCountsUpgradeAction::Unchanged);
    }
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the counts row was deleted"
    );
    assert_eq!(
        raw_count(&est, REFERENCES),
        1,
        "the reference row was deleted"
    );
    assert!(
        est.probe.mutations().is_empty(),
        "the gate wrote: {:?}",
        est.probe.mutations()
    );

    let caught = catch_unwind(AssertUnwindSafe(|| {
        verify_integrity(&est.base, "undecodable-timestamp")
    }));
    let message = panic_text(caught.expect_err(
        "the shared runner must refuse an undecodable reference row; if it no longer does, update this test",
    ));
    assert!(
        message.contains("count_references"),
        "the runner's refusal must name the reference read: {message}"
    );
}

/// A valid referenced retired generation is integrity-clean before and after the delete,
/// because the delete keeps the counts row the reference points at.
#[test]
fn a_valid_referenced_retired_generation_is_integrity_clean() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("integrity-referenced");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    seed_reference(&est, RI_ID, RETIRED_VERSION, "doc-1");
    assert_integrity(&est.base, "valid-referenced-before");

    let _inspected = est.store.inspect_retired_legacy_counts().expect("inspect");
    let _report = est.store.delete_retired_legacy_counts().expect("delete");

    assert_integrity(&est.base, "valid-referenced-after");
    assert!(
        raw_counts_row_present(&est, RI_ID, RETIRED_VERSION),
        "the counts row was deleted"
    );
}
