// codechi:test rit
use super::*;

// ── Scoped dense reads (scope before top-k, SPEC 2.45.0) ────────────────────

/// The scoped nearest lane ranks only the scope's rows: every hit is in scope
/// and the list is the scope's brute-force top-k, ids and values.
#[test]
fn scoped_nearest_is_the_scopes_true_top_k() {
    let _guard = shared_lock();
    use corpus_kit::FloatLaneOutcome;
    use synapsekit::engine::metric::FloatMetric;
    let engine = thirty_doc_engine();
    let scope = scoped_test_scope();
    let vectors = engine.embed_query_per_signal("text 7 of thirty");
    let scoped = engine.float_nearest_per_signal_with_discrimination_within(
        "text 7 of thirty", &vectors, 4, FloatMetric::Cosine, &scope);
    let truth = brute_force_scoped(&engine, "text 7 of thirty", &scope, 4, true);
    assert_eq!(scoped.iter().map(|(m, _, _)| m.as_str()).collect::<Vec<_>>(), vec!["test-spread-a", "test-spread-b"]);
    for (model, outcome, disc) in &scoped {
        let FloatLaneOutcome::Hits(hits) = outcome else { panic!("{model}: expected hits, got {outcome:?}") };
        assert!(hits.iter().all(|(id, _)| scope.contains(id)), "{model}: every hit is in scope");
        assert_eq!(hits, &truth[model], "{model}: the scope's top-k, ids and back-fill values");
        assert!(disc.is_some(), "{model}: a hit list carries its discrimination signal");
        assert_eq!(hits.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), SCOPED_CONFORMANCE_VECTOR.to_vec(),
                   "{model}: the cross-port conformance vector");
    }
}

/// The unscoped estate-wide head does not hold the scope's k here, while the
/// scoped read fills it: the defect the scope-first read removes.
#[test]
fn the_estate_head_starves_the_scope() {
    let _guard = shared_lock();
    use corpus_kit::FloatLaneOutcome;
    use synapsekit::engine::metric::FloatMetric;
    let engine = thirty_doc_engine();
    let scope = scoped_test_scope();
    let vectors = engine.embed_query_per_signal("text 7 of thirty");
    let global = engine.float_nearest_per_signal_with_discrimination_embedded("text 7 of thirty", &vectors, 4, FloatMetric::Cosine);
    let scoped = engine.float_nearest_per_signal_with_discrimination_within(
        "text 7 of thirty", &vectors, 4, FloatMetric::Cosine, &scope);
    for (g, s) in global.iter().zip(scoped.iter()) {
        let (FloatLaneOutcome::Hits(gh), FloatLaneOutcome::Hits(sh)) = (&g.1, &s.1) else { panic!("{}: expected hits", g.0) };
        assert!(gh.iter().filter(|(id, _)| scope.contains(id)).count() < 4, "{}: the head does not hold the scope's k", g.0);
        assert_eq!(sh.len(), 4, "{}: the scoped read fills its k", s.0);
    }
}

/// A scope that holds every row returns the unscoped list: the same ids in
/// the same order, and values within one quantisation step (1e-4). The
/// scoped read scores with the back-fill kernel (`float_distance`) and the
/// unscoped read with the resident index's, which round apart in the last
/// place on this fixture (0.9113 against 0.9112), so exact value equality is
/// not the contract; the order is.
#[test]
fn a_scope_of_every_row_equals_the_unscoped_read() {
    let _guard = shared_lock();
    use corpus_kit::FloatLaneOutcome;
    use synapsekit::engine::metric::FloatMetric;
    let engine = thirty_doc_engine();
    let all: std::collections::HashSet<String> = (0..30).map(|i| format!("doc{i:02}")).collect();
    let vectors = engine.embed_query_per_signal("text 12 of thirty");
    let global = engine.float_nearest_per_signal_with_discrimination_embedded("text 12 of thirty", &vectors, 5, FloatMetric::Cosine);
    let scoped = engine.float_nearest_per_signal_with_discrimination_within(
        "text 12 of thirty", &vectors, 5, FloatMetric::Cosine, &all);
    for (g, s) in global.iter().zip(scoped.iter()) {
        let (FloatLaneOutcome::Hits(gh), FloatLaneOutcome::Hits(sh)) = (&g.1, &s.1) else { panic!("{}: expected hits", g.0) };
        assert_eq!(gh.iter().map(|(id, _)| id).collect::<Vec<_>>(), sh.iter().map(|(id, _)| id).collect::<Vec<_>>(),
                   "{}: same ids in the same order", g.0);
        for ((_, a), (_, b)) in gh.iter().zip(sh.iter()) {
            assert!((a - b).abs() <= 1.0e-4 + f32::EPSILON, "{}: values within one quantisation step", g.0);
        }
        assert_eq!(g.2.is_some(), s.2.is_some());
    }
}

/// An empty scope ranks nothing and is not dark; a scope whose ids hold no
/// stored row reports no float rows, as an estate with none does.
#[test]
fn empty_and_rowless_scopes() {
    let _guard = shared_lock();
    use corpus_kit::FloatLaneOutcome;
    use synapsekit::engine::metric::FloatMetric;
    let engine = thirty_doc_engine();
    let vectors = engine.embed_query_per_signal("text 3 of thirty");
    let empty = engine.float_nearest_per_signal_with_discrimination_within(
        "text 3 of thirty", &vectors, 4, FloatMetric::Cosine, &std::collections::HashSet::new());
    for (model, outcome, disc) in &empty {
        assert!(matches!(outcome, FloatLaneOutcome::Hits(h) if h.is_empty()), "{model}: empty hit list, got {outcome:?}");
        assert!(disc.is_none());
    }
    let rowless: std::collections::HashSet<String> = ["never-indexed".to_string()].into_iter().collect();
    let none = engine.float_nearest_per_signal_with_discrimination_within(
        "text 3 of thirty", &vectors, 4, FloatMetric::Cosine, &rowless);
    for (model, outcome, _) in &none {
        assert!(matches!(outcome, FloatLaneOutcome::UnavailableNoFloatRows), "{model}: no float rows, got {outcome:?}");
    }
}

/// The scoped farthest lane is the scope's brute-force bottom-k.
#[test]
fn scoped_farthest_is_the_scopes_bottom_k() {
    let _guard = shared_lock();
    use corpus_kit::FloatLaneOutcome;
    use synapsekit::engine::metric::FloatMetric;
    let engine = thirty_doc_engine();
    let scope = scoped_test_scope();
    let scoped = engine.float_farthest_per_signal_within("text 7 of thirty", 3, FloatMetric::Cosine, &scope);
    let truth = brute_force_scoped(&engine, "text 7 of thirty", &scope, 3, false);
    for (model, outcome) in &scoped {
        let FloatLaneOutcome::Hits(hits) = outcome else { panic!("{model}: expected hits, got {outcome:?}") };
        assert_eq!(hits, &truth[model], "{model}: the scope's bottom-k");
    }
}
