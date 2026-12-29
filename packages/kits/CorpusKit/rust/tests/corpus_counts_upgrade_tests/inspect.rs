// codechi:test zit
use super::*;

// ─── Tests: inspect is deterministic and read-only ───────────────────────────

/// One fixture row per distinct key, inserted in reverse key order: inspect lists each
/// row once in byte-key order, and a second inspect is identical.
#[test]
fn inspect_lists_every_row_once_in_key_order() {
    let vectors = unique_key_vectors();
    let est = open_estate("order");
    let reversed: Vec<Vector> = vectors.iter().rev().cloned().collect();
    seed_all_vectors(&est, &reversed);

    let first = est
        .store
        .inspect_retired_legacy_counts()
        .expect("first inspect");
    let second = est
        .store
        .inspect_retired_legacy_counts()
        .expect("second inspect");
    assert_eq!(first, second, "two inspects of one store must be identical");

    let listed: Vec<(String, String)> = first
        .observations
        .iter()
        .map(|obs| (obs.model_id.clone(), obs.model_version.clone()))
        .collect();
    let expected: Vec<(String, String)> = vectors
        .iter()
        .map(Vector::key)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(listed, expected, "observations are key-sorted, one per row");
}

/// Inspect writes nothing: no insert, upsert, update or delete reaches the store, and the
/// stored rows are byte-for-byte the same afterwards. A referenced row is included so the
/// reference count is read too.
#[test]
fn inspect_writes_nothing() {
    let vectors = unique_key_vectors();
    let est = open_estate("read-only");
    seed_all_vectors(&est, &vectors);
    seed_reference(&est, RI_ID, RETIRED_VERSION, "doc-1");
    let before = snapshot(&est.base);

    est.probe.clear_log();
    let _report = est.store.inspect_retired_legacy_counts().expect("inspect");

    let mutations = est.probe.mutations();
    assert!(mutations.is_empty(), "inspect issued writes: {mutations:?}");
    assert_eq!(snapshot(&est.base), before, "inspect changed stored rows");
}

/// A blob shorter than five bytes has a partial magic and no format byte. Both checks use
/// a foreign identity, so the classification is Preserved whatever the bytes say.
#[test]
fn short_counts_report_partial_magic_and_no_format_byte() {
    let est = open_estate("short");
    seed_counts(&est, FOREIGN_ID, "9.9.9", vec![0x52, 0x49, 0x43]);
    seed_counts(&est, FOREIGN_ID, "8.8.8", vec![0x4c, 0x53, 0x41, 0x43]);

    let report = est.store.inspect_retired_legacy_counts().expect("inspect");

    let three = must_find(&report, FOREIGN_ID, "9.9.9");
    assert_eq!(
        three.magic_hex, "524943",
        "three bytes give a six-digit magic"
    );
    assert_eq!(three.format_version, None, "no fifth byte, so no format");
    assert_eq!(format!("{:?}", three.classification), "Preserved");
    let four = must_find(&report, FOREIGN_ID, "8.8.8");
    assert_eq!(
        four.magic_hex, "4c534143",
        "four bytes give an eight-digit magic"
    );
    assert_eq!(four.format_version, None, "no fifth byte, so no format");
}
