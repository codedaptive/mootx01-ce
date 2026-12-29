// codechi:test rit
//! No participant deletes a serving generation, and a failed commit discards every
//! participant's writes and memory effects.

use super::*;

/// On a malformed registry row (building, shadow == serving), clear refuses, abandon skips
/// the model and begin skips the stale-row delete: no serving row is deleted.
#[test]
fn participants_never_delete_serving_generation() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let malformed = BTreeMap::from([
            ("model_id".to_string(), TypedValue::Text(MODEL.to_string())),
            ("serving_generation".to_string(), TypedValue::Int(1)),
            ("shadow_generation".to_string(), TypedValue::Int(1)),
            ("shadow_state".to_string(), TypedValue::Text("building".to_string())),
        ]);
        rig.inner
            .row_store()
            .upsert("vector_generations", malformed, &["model_id".to_string()])
            .expect("malformed registry row");
        rig.add(&inputs(MODEL, "serving", 500, 3));
        let serving = vec!["serving-0", "serving-1", "serving-2"];
        assert_eq!(rig.items_at(MODEL, 1), serving, "{}", rig.case("setup"));
        let mut cleared = None;
        let _ = boundary(&rig.store, |rows| {
            cleared = Some(rig.store.clear_owned_shadow_generation_into(MODEL, 1, rows));
            Ok(())
        });
        assert_invalid_payload(&cleared.expect("the body ran"), &rig.case("clear"));
        assert_eq!(rig.items_at(MODEL, 1), serving, "{}", rig.case("after clear"));
        let abandoned = boundary(&rig.store, |rows| rig.store.abandon_shadow_generation_into(&[MODEL], rows))
            .expect("abandon into commits");
        assert_eq!(abandoned.get(MODEL).copied().unwrap_or(0), 0, "{}", rig.case("abandon deletes nothing"));
        assert_eq!(rig.items_at(MODEL, 1), serving, "{}", rig.case("after abandon"));
        assert_eq!(
            rig.registry(MODEL),
            Some(Reg { serving: 1, shadow: Some(1), state: Some("building".to_string()) }),
            "{}",
            rig.case("abandon skipped the model")
        );
        let begun = boundary(&rig.store, |rows| rig.store.begin_shadow_generation_into(&[MODEL], rows));
        assert_eq!(begun, Ok(HashMap::from([(MODEL.to_string(), 2)])), "{}", rig.case("begin"));
        assert_eq!(rig.items_at(MODEL, 1), serving, "{}", rig.case("after begin"));
    }
}

/// A commit that fails after the body returned leaves everything as it was: durable rows,
/// serving generations, shadows, peaks, served results and claims. The store is not left
/// exclusive.
#[test]
fn failed_commit_leaves_everything_unchanged() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 600, 3);
        rig.publish_base(THIRD_MODEL, "third", 610, 2);
        rig.begin(OTHER_MODEL);
        rig.add(&inputs(OTHER_MODEL, "other", 620, 2));
        let (durable, memory) = (rig.durable(), rig.memory());
        let served = (rig.served(MODEL), rig.served(THIRD_MODEL), rig.served(OTHER_MODEL));
        let fault = StorageError::BackendError { underlying: "injected commit failure".to_string() };
        let commit_fault = fault.clone();
        rig.tap.arm_before_commit(Box::new(move || Err(commit_fault)));
        let outcome = boundary(&rig.store, |rows| {
            rig.store.begin_shadow_generation_into(&[MODEL], rows)?;
            rig.store.add_payloads_into(&inputs(MODEL, "session", 630, 2), rows)?;
            rig.store.publish_shadow_registry_into(&[OTHER_MODEL], rows)?;
            rig.store.add_payloads_into(&inputs(THIRD_MODEL, "session", 640, 1), rows)?;
            rig.claims.register_claim_into(CONSUMER, &claim_key(), NOW_MS, rows)?;
            advance_token(rows, 1).map_err(store_unavailable)
        });
        assert_eq!(outcome, Err(store_unavailable(fault)), "{}", rig.case("commit failure"));
        assert_eq!(rig.durable(), durable, "{}", rig.case("durable state"));
        assert_eq!(rig.memory(), memory, "{}", rig.case("store state"));
        assert_eq!(
            (rig.served(MODEL), rig.served(THIRD_MODEL), rig.served(OTHER_MODEL)),
            served,
            "{}",
            rig.case("served results")
        );
        boundary(&rig.store, |_| Ok(())).expect("the store is not left exclusive");
    }
}
