// codechi:test rit
use super::*;

// T1: recall omits the tombstoned id whose rows a foreign claim retained.
#[test]
fn recall_omits_a_tombstoned_id_whose_vector_rows_a_foreign_claim_retains() {
    let (engine, storage) = tombstoned_fixture(true);
    // Precondition: the foreign claim kept a's vector rows in both lanes of
    // both signals. Without these rows the recall assertion proves nothing.
    for model in SIGNALS {
        for lane in LANES {
            assert!(
                vector_items(&storage, model, lane).contains("a"),
                "precondition: {model} lane {lane} lost the row of a"
            );
        }
    }
    let ids = recall_ids(&engine, QUERY, 10);
    assert!(!has(&ids, "a"), "tombstoned a returned by recall: {ids:?}");
}

// T2 (GUARD): the live sibling of the tombstone is still recalled.
#[test]
fn recall_keeps_the_live_sibling_of_a_tombstone() {
    let (engine, _storage) = tombstoned_fixture(true);
    let ids = recall_ids(&engine, QUERY, 10);
    assert!(has(&ids, "b"), "live b missing from recall: {ids:?}");
}

// T3 (unscoped): no float signal returns the tombstoned id; the live id is returned.
#[test]
fn float_lane_omits_a_tombstoned_id_in_every_signal() {
    let _guard = shared_lock();
    let (engine, _storage) = tombstoned_fixture(true);
    let per_signal = engine.float_nearest_per_signal(QUERY, 10, FloatMetric::Cosine);
    assert_eq!(per_signal.len(), SIGNALS.len(), "every held signal answers");
    for (signal, outcome) in &per_signal {
        let ids = hit_ids(signal, outcome);
        assert!(!has(&ids, "a"), "{signal}: tombstoned a in float hits {ids:?}");
        assert!(has(&ids, "b"), "{signal}: live b missing from float hits {ids:?}");
    }
}

// T3 (scoped, with discrimination, within {a, b}): the tombstone is dropped from the scope.
#[test]
fn scoped_float_lane_omits_a_tombstoned_id_in_every_signal() {
    let _guard = shared_lock();
    let (engine, _storage) = tombstoned_fixture(true);
    let scope: HashSet<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
    let per_signal = engine.float_nearest_per_signal_with_discrimination_within(
        QUERY,
        &HashMap::new(),
        10,
        FloatMetric::Cosine,
        &scope,
    );
    assert_eq!(per_signal.len(), SIGNALS.len(), "every held signal answers");
    for (signal, outcome, _) in &per_signal {
        let ids = hit_ids(signal, outcome);
        assert!(!has(&ids, "a"), "{signal}: tombstoned a in scoped float hits {ids:?}");
        assert!(has(&ids, "b"), "{signal}: live b missing from scoped float hits {ids:?}");
    }
}

// T4 (limit honesty, recall): removed ids that fill the first candidate pass do not
// starve the single live id.
#[test]
fn recall_returns_the_live_id_when_removed_ids_fill_the_first_pass() {
    // 33 removed IDs exceed recall's max(limit * 4, 32) first pool at limit 1.
    let (engine, _storage) = crowd_fixture(33);
    assert_eq!(recall_ids(&engine, QUERY, 1), vec!["live".to_string()]);
}

// T4 (limit honesty, float lane): same as above, per signal.
#[test]
fn float_lane_returns_the_live_id_when_removed_ids_fill_the_first_pass() {
    let _guard = shared_lock();
    // Five removed IDs exceed float's limit * 4 first pool at limit 1.
    let (engine, _storage) = crowd_fixture(5);
    let per_signal = engine.float_nearest_per_signal(QUERY, 1, FloatMetric::Cosine);
    assert_eq!(per_signal.len(), SIGNALS.len(), "every held signal answers");
    for (signal, outcome) in per_signal {
        assert_eq!(
            hit_ids(&signal, &outcome),
            vec!["live".to_string()],
            "{signal}: removed ids starved the float lane"
        );
    }
}

// T5 (GUARD): BM25 omits the removed id; the live sibling is still returned.
#[test]
fn bm25_top_k_omits_a_removed_id() {
    let (engine, _storage) = tombstoned_fixture(true);
    let ids: Vec<String> = engine
        .bm25_top_k(QUERY, 10)
        .expect("bm25")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert!(!has(&ids, "a"), "removed a returned by bm25: {ids:?}");
    assert!(has(&ids, "b"), "live b missing from bm25: {ids:?}");
}
