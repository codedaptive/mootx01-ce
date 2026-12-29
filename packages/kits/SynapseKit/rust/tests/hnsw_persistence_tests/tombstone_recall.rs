// codechi:test zit
//! Tombstone sequences and upserts never suppress recall.

// ── entry-point repair — tombstone sequence never suppresses recall ────

/// tombstoning each node in sequence must never suppress recall of remaining
/// live nodes. `tombstone` calls `repair_entry_point()`, so search always starts from a live seed.
#[test]
fn tombstone_sequence_never_suppresses_recall() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcb1-model";

    idx.insert("a".to_string(), model_id.to_string(), vec![1.0, 0.0, 0.0]);
    idx.insert("b".to_string(), model_id.to_string(), vec![0.0, 1.0, 0.0]);
    idx.insert("c".to_string(), model_id.to_string(), vec![0.0, 0.0, 1.0]);

    let baseline = idx.search(&[1.0, 0.0, 0.0], model_id, 3).expect("baseline");
    assert!(!baseline.is_empty(), "baseline: search must return results before any tombstone");

    // Tombstone "a" — "b" and "c" must remain reachable.
    idx.tombstone("a");
    let r1 = idx.search(&[0.0, 1.0, 0.0], model_id, 3).expect("search after tomb a");
    assert!(
        !r1.is_empty(),
        "after tombstoning 'a', live nodes must be reachable; \
         entry-point repair must have promoted a live seed. Got empty."
    );
    assert!(
        !r1.iter().any(|m| m.item_id == "a"),
        "tombstoned 'a' must not appear in results"
    );

    // Tombstone "b" — only "c" remains.
    idx.tombstone("b");
    let r2 = idx.search(&[0.0, 0.0, 1.0], model_id, 3).expect("search after tomb b");
    assert!(
        !r2.is_empty(),
        "after tombstoning 'a' and 'b', 'c' must be reachable. Got empty."
    );
    assert_eq!(
        r2.iter().map(|m| m.item_id.as_str()).collect::<Vec<_>>(),
        vec!["c"],
        "'c' must be the sole result after 'a' and 'b' are tombstoned"
    );

    // All tombstoned — search must return empty.
    idx.tombstone("c");
    let r3 = idx.search(&[0.0, 0.0, 1.0], model_id, 3).expect("search after all tombstoned");
    assert!(
        r3.is_empty(),
        "all nodes tombstoned — search must return empty. Got {:?}.",
        r3.iter().map(|m| &m.item_id).collect::<Vec<_>>()
    );
}

// ── upsert does not suppress recall ───────────────────────────────────

/// calling `insert` on an existing item ID
/// (upsert) tombstones the old node. At least one upsert in a sequence will
/// tombstone the current entry point. Search must stay non-empty after
/// every upsert because `repair_entry_point()` maintains a live seed.
#[test]
fn upsert_does_not_suppress_recall() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcb2-model";

    idx.insert("a".to_string(), model_id.to_string(), vec![1.0, 0.0, 0.0]);
    idx.insert("b".to_string(), model_id.to_string(), vec![0.0, 1.0, 0.0]);
    idx.insert("c".to_string(), model_id.to_string(), vec![0.0, 0.0, 1.0]);

    let upserts: &[(&str, Vec<f32>)] = &[
        ("a", vec![-1.0,  0.0,  0.0]),
        ("b", vec![ 0.0, -1.0,  0.0]),
        ("c", vec![ 0.0,  0.0, -1.0]),
    ];

    for (id, vec) in upserts {
        idx.insert(id.to_string(), model_id.to_string(), vec.clone());

        let live = idx.live_count();
        assert!(live >= 1, "invariant: live_count must be >= 1 after upserting {}", id);

        let results = idx.search(&[1.0, 0.0, 0.0], model_id, 3).expect("search after upsert");
        assert!(
            !results.is_empty(),
            "after upserting '{}', search must return non-empty; \
             live_count={}, got empty — entry-point repair must maintain a live seed.",
            id, live
        );
    }
}
