// codechi:test rit
//! Commit effects on publication: a committed boundary owes publication at
//! once, a registry publish retires the old graph, the resident publish and
//! rebuild serve the new generation, and a failed resident publish retries
//! without replaying anything durable.

use super::*;

/// A commit whose only effect is a serving payload owes publication synchronously: with
/// receipt held, an immediate resident publish serves the session row.
#[test]
fn serving_payload_only_commit_is_published_immediately() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 1_400, 3);
        rig.gate.hold();
        boundary(&rig.store, |rows| rig.store.add_payloads_into(&inputs(MODEL, "session", 1_410, 1), rows))
            .expect("boundary commits");
        rig.store.publish_resident_index().expect("resident publish");
        assert_eq!(rig.top(MODEL, 1_410), Some(("session-0".to_string(), 0, 0)), "{}", rig.case("served"));
    }
}

/// A commit whose only effect is a registry publish completes, and an immediate resident
/// publish serves the new generation's rows and none of the old.
#[test]
fn registry_only_commit_completes_and_publishes_immediately() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 1_500, 2);
        let building = rig.begin(MODEL);
        // Hold shadow receipts so they do not give the subscribed worker row-read work before the boundary.
        rig.gate.hold();
        rig.add(&inputs(MODEL, "shadow", 1_510, 2));
        boundary(&rig.store, |rows| rig.store.publish_shadow_registry_into(&[MODEL], rows))
            .expect("registry-only boundary completes");
        assert_eq!(rig.store.serving_generation(MODEL), Ok(building), "{}", rig.case("serving"));
        rig.store.publish_resident_index().expect("resident publish");
        assert_eq!(rig.top(MODEL, 1_510), Some(("shadow-0".to_string(), 0, building)), "{}", rig.case("served"));
        assert_eq!(
            rig.served(MODEL),
            vec![("shadow-0".to_string(), building), ("shadow-1".to_string(), building)],
            "{}",
            rig.case("only the new generation")
        );
    }
}

/// Boundary publish deletes the retired graph rows; the caller's resident publish and
/// rebuild then persist a graph at G, which serves the next float query.
#[test]
fn boundary_publish_then_resident_publish_and_rebuild_persists_graph() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let building = float_swap_setup(&rig);
        boundary(&rig.store, |rows| rig.store.publish_shadow_registry_into(&[MODEL], rows))
            .expect("boundary commits");
        assert_eq!(rig.graph_generations(MODEL), Vec::<i64>::new(), "{}", rig.case("retired graph rows deleted"));
        rig.store.publish_resident_index().expect("resident publish");
        rig.store.rebuild_hnsw_index(MODEL).expect("rebuild");
        assert_eq!(rig.graph_generations(MODEL), vec![building], "{}", rig.case("graph persisted at G"));
        let hits = rig.store.find_nearest_float(&float_vector(100), MODEL, 3, FloatMetric::Cosine).expect("float");
        assert_eq!(hits.first().map(|hit| hit.item_id.as_str()), Some("fshadow-0"), "{}", rig.case("top hit"));
        assert_eq!(rig.store.last_served_graph_generation(MODEL), Some(building), "{}", rig.case("graph served"));
    }
}

/// After the boundary publish and the resident publish, before any rebuild, float queries
/// answer exactly from G's rows and no graph is resident.
#[test]
fn boundary_publish_before_rebuild_serves_exact() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let building = float_swap_setup(&rig);
        boundary(&rig.store, |rows| rig.store.publish_shadow_registry_into(&[MODEL], rows))
            .expect("boundary commits");
        rig.store.publish_resident_index().expect("resident publish");
        let hits = rig.store.find_nearest_float(&float_vector(100), MODEL, 8, FloatMetric::Cosine).expect("float");
        let items: BTreeSet<String> = hits.iter().map(|hit| hit.item_id.clone()).collect();
        let shadow: BTreeSet<String> = (0..8).map(|i| format!("fshadow-{i}")).collect();
        assert_eq!(items, shadow, "{}", rig.case("exactly G's rows"));
        assert_eq!(hits.first().map(|hit| hit.item_id.as_str()), Some("fshadow-0"), "{}", rig.case("exact top"));
        assert!(hits.iter().all(|hit| hit.generation == building), "{}", rig.case("generation"));
        assert!(!rig.store.hnsw_index_resident(MODEL), "{}", rig.case("no graph resident"));
        assert_eq!(rig.graph_generations(MODEL), Vec::<i64>::new(), "{}", rig.case("no persisted graph"));
    }
}

/// A recovery fault on the first post-commit resident publish surfaces an error and
/// replays nothing durable; the retry succeeds and serves G.
#[test]
fn resident_publish_failure_retries_without_replay() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 1_600, 2);
        let building = rig.begin(MODEL);
        // Hold shadow receipts so they do not give the subscribed worker row-read work before the boundary.
        rig.gate.hold();
        rig.add(&inputs(MODEL, "shadow", 1_610, 2));
        boundary(&rig.store, |rows| {
            rig.store.publish_shadow_registry_into(&[MODEL], rows)?;
            advance_token(rows, 1).map_err(store_unavailable)
        })
        .expect("boundary commits");
        let durable = rig.durable();
        let writes = (rig.tap.writes_to("vector_generations"), rig.tap.writes_to(CALLER_TABLE));
        rig.tap.arm(READS, "vectors", Moment::Before, Box::new(|| {
            Err(StorageError::BackendError { underlying: "injected recovery fault".to_string() })
        }));
        assert!(rig.store.publish_resident_index().is_err(), "{}", rig.case("first publish fails"));
        assert_eq!(rig.durable(), durable, "{}", rig.case("registry and token unchanged"));
        rig.store.publish_resident_index().expect("retry succeeds");
        assert_eq!(rig.durable(), durable, "{}", rig.case("no replay"));
        assert_eq!(
            (rig.tap.writes_to("vector_generations"), rig.tap.writes_to(CALLER_TABLE)),
            writes,
            "{}",
            rig.case("no durable transition written again")
        );
        assert_eq!(rig.top(MODEL, 1_610), Some(("shadow-0".to_string(), 0, building)), "{}", rig.case("served"));
    }
}
