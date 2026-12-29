// codechi:test rit
// Past 150 lines: the three exact-key cases of the counts upgrade delete: only the retired key is considered, only owned rows go, in one serializable transaction.
use super::*;

// ─── Tests: exact-key isolation and races between inspect and delete ─────────

/// Only the exact retired key is considered. The same stock frame at the current version,
/// and under a foreign identity, is preserved with its references. A reference at another
/// key does not count against the retired key.
#[test]
fn only_the_exact_retired_key_is_considered() {
    let vectors = load_vectors();
    let ri = stock(&vectors, "OwnedRetiredRI", RI_ID);
    let est = open_estate("isolation");
    seed_counts(&est, RI_ID, RETIRED_VERSION, ri.counts.clone());
    seed_counts(&est, RI_ID, CURRENT_VERSION, ri.counts.clone());
    seed_counts(&est, FOREIGN_ID, RETIRED_VERSION, ri.counts.clone());
    seed_reference(&est, RI_ID, CURRENT_VERSION, "doc-current");
    seed_reference(&est, FOREIGN_ID, RETIRED_VERSION, "doc-foreign");
    let before = snapshot(&est.base);

    est.probe.clear_log();
    let inspected = est.store.inspect_retired_legacy_counts().expect("inspect");
    assert_eq!(
        must_find(&inspected, RI_ID, RETIRED_VERSION).action,
        CorpusCountsUpgradeAction::WouldDelete
    );
    assert_eq!(
        must_find(&inspected, RI_ID, RETIRED_VERSION).reference_count,
        0
    );
    for (model_id, model_version) in [(RI_ID, CURRENT_VERSION), (FOREIGN_ID, RETIRED_VERSION)] {
        let obs = must_find(&inspected, model_id, model_version);
        assert_eq!(
            obs.action,
            CorpusCountsUpgradeAction::Unchanged,
            "{model_id}@{model_version}"
        );
        assert_eq!(
            obs.reference_count, 1,
            "{model_id}@{model_version} keeps its own reference"
        );
    }

    let report = est.store.delete_retired_legacy_counts().expect("delete");
    assert_eq!(
        must_find(&report, RI_ID, RETIRED_VERSION).action,
        CorpusCountsUpgradeAction::Deleted
    );
    for (model_id, model_version) in [(RI_ID, CURRENT_VERSION), (FOREIGN_ID, RETIRED_VERSION)] {
        assert_eq!(
            must_find(&report, model_id, model_version).action,
            CorpusCountsUpgradeAction::Unchanged,
            "{model_id}@{model_version}"
        );
    }
    assert_eq!(
        snapshot(&est.base),
        without_counts_keys(&before, &[(RI_ID, RETIRED_VERSION)]),
        "only the exact retired counts row may change"
    );
}

/// Curated distinct-key fixture rows coexist in one estate. Delete removes exactly
/// the owned rows and retains every other selected row byte-for-byte. Same-key
/// negative variants are verified independently by the per-vector estate test.
/// The store writes once per owned row and nothing else.
#[test]
fn delete_removes_only_the_owned_rows_and_keeps_every_other_fixture_row() {
    let vectors = unique_key_vectors();
    let est = open_estate("keep-all");
    seed_all_vectors(&est, &vectors);
    let before = snapshot(&est.base);
    let owned: Vec<&Vector> = vectors.iter().filter(|v| v.is_owned()).collect();
    assert!(
        !owned.is_empty(),
        "the fixture carries no owned rows to delete"
    );

    est.probe.clear_log();
    let report = est.store.delete_retired_legacy_counts().expect("delete");

    for vector in &vectors {
        let obs = must_find(&report, &vector.model_id, &vector.model_version);
        assert_eq!(
            obs.classification,
            classification_variant(&vector.classification),
            "{}",
            vector.name
        );
        if vector.is_owned() {
            assert_eq!(
                obs.action,
                CorpusCountsUpgradeAction::Deleted,
                "{}",
                vector.name
            );
            assert!(
                !raw_counts_row_present(&est, &vector.model_id, &vector.model_version),
                "{} was not deleted",
                vector.name
            );
        } else {
            assert_eq!(
                obs.action,
                CorpusCountsUpgradeAction::Unchanged,
                "{}",
                vector.name
            );
            assert_eq!(
                stored_counts(&est, &vector.model_id, &vector.model_version),
                Some(vector.counts.clone()),
                "{} changed",
                vector.name
            );
        }
    }

    let owned_keys: Vec<(&str, &str)> = owned
        .iter()
        .map(|v| (v.model_id.as_str(), v.model_version.as_str()))
        .collect();
    assert_eq!(
        snapshot(&est.base),
        without_counts_keys(&before, &owned_keys),
        "only the owned counts rows may change"
    );
    let mutations = est.probe.mutations();
    assert_eq!(
        mutations.len(),
        owned.len(),
        "one DELETE per owned row: {mutations:?}"
    );
    assert!(
        mutations
            .iter()
            .all(|access| access.op == "delete" && access.table == COUNTS),
        "every write is a counts DELETE: {mutations:?}"
    );
}

/// SPEC:1734; Swift `deleteUsesOneSerializableTransaction`.
#[test]
fn delete_uses_one_serializable_transaction() {
    let vectors = load_vectors();
    let est = open_estate("delete-serializable");
    seed_counts(&est, RI_ID, RETIRED_VERSION, stock(&vectors, "OwnedRetiredRI", RI_ID).counts.clone());
    est.probe.clear_log();
    let report = est.store.delete_retired_legacy_counts().expect("delete");
    assert_eq!(must_find(&report, RI_ID, RETIRED_VERSION).action, CorpusCountsUpgradeAction::Deleted);
    let transactions: Vec<_> = est.probe.accesses().into_iter().filter(|a| a.op == "transaction").collect();
    assert_eq!(transactions.len(), 1);
    assert_eq!(transactions[0].detail, format!("{:?}", IsolationLevel::Serializable));
}
