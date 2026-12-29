// codechi:test zit
//! reconcile_model_vectors: deletes stale rows, upserts expected ones, refuses
//! cross-partition inputs, is idempotent.

use super::*;

#[test]
fn reconcile_deletes_stale_upserts_expected_leaves_others_alone() {
    let (store, storage) = fresh_store();
    store
        .add_payloads(&[
            binary_input("stays", "model-a", 1),
            binary_input("stale", "model-a", 2),
            binary_input("other", "model-b", 3),
        ])
        .expect("seed");
    let before = row_baseline(&storage);

    let (removed, upserted) = store
        .reconcile_model_vectors(
            "model-a",
            &[
                binary_input("stays", "model-a", 1),
                binary_input("fresh", "model-a", 9),
            ],
        )
        .expect("reconcile");
    assert_eq!(removed, 1);
    assert_eq!(upserted, 2);

    let after = row_baseline(&storage);
    assert!(after.get("model-a|stale|0").is_none());
    assert_eq!(after.get("model-a|stays|0"), before.get("model-a|stays|0"));
    assert!(after.get("model-a|fresh|0").is_some());
    // The other model's partition is untouched byte for byte.
    assert_eq!(after.get("model-b|other|0"), before.get("model-b|other|0"));

    // Search coherence after the scoped rebuild.
    let hits = store
        .find_nearest(&engram(9), "model-a", 10)
        .expect("search");
    assert!(hits.iter().any(|h| h.item_id == "fresh"));
    assert!(!hits.iter().any(|h| h.item_id == "stale"));
}

#[test]
fn reconcile_rejects_cross_partition_inputs() {
    let (store, _storage) = fresh_store();
    let result = store.reconcile_model_vectors(
        "model-a",
        &[binary_input("x", "model-b", 1)],
    );
    assert!(result.is_err());
}

#[test]
fn reconcile_is_idempotent() {
    let (store, storage) = fresh_store();
    let expected = vec![
        binary_input("a", "model-a", 1),
        binary_input("b", "model-a", 2),
    ];
    store
        .reconcile_model_vectors("model-a", &expected)
        .expect("first");
    let first = row_baseline(&storage);
    let (removed, _) = store
        .reconcile_model_vectors("model-a", &expected)
        .expect("second");
    assert_eq!(removed, 0);
    assert_eq!(row_baseline(&storage), first);
}
