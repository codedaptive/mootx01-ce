// codechi:test zit
//! The generation participants inside a session (S-288): registry publish flips
//! only building rows, and begin into allocates past abandoned numbers and caches
//! nothing when it rolls back.

use super::*;

/// Publish into flips only building rows (S-288 rule 2): an abandoned shadow and a NULL
/// shadow are left as they are, beside a building model that flips.
#[test]
fn publish_registry_into_skips_abandoned_shadow() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let abandoned = rig.begin(MODEL);
        rig.store.abandon_shadow_generation(&[MODEL]).expect("ordinary abandon");
        let building = rig.begin(OTHER_MODEL);
        rig.begin(THIRD_MODEL);
        rig.store.publish_shadow_generation(&[THIRD_MODEL]).expect("ordinary publish");
        let (model_before, third_before) = (rig.registry(MODEL), rig.registry(THIRD_MODEL));
        assert_eq!(
            model_before,
            Some(Reg { serving: 0, shadow: Some(abandoned), state: Some("abandoned".to_string()) }),
            "{}",
            rig.case("setup")
        );
        boundary(&rig.store, |rows| rig.store.publish_shadow_registry_into(&[MODEL, OTHER_MODEL, THIRD_MODEL], rows))
            .expect("publish into commits");
        assert_eq!(rig.registry(MODEL), model_before, "{}", rig.case("abandoned shadow skipped"));
        assert_eq!(rig.registry(THIRD_MODEL), third_before, "{}", rig.case("NULL shadow skipped"));
        assert_eq!(
            rig.registry(OTHER_MODEL),
            Some(Reg { serving: building, shadow: None, state: Some("pending-reclaim".to_string()) }),
            "{}",
            rig.case("building shadow flipped")
        );
        assert_eq!(rig.store.serving_generation(MODEL), Ok(0), "{}", rig.case("serving unchanged"));
        assert_eq!(rig.store.serving_generation(OTHER_MODEL), Ok(building), "{}", rig.case("serving flipped"));
    }
}

/// Begin into allocates past a retained abandoned number, and the committed begin routes
/// later ordinary writes to the new shadow.
#[test]
fn begin_into_allocates_beyond_abandoned_shadow() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let abandoned = rig.begin(MODEL);
        rig.store.abandon_shadow_generation(&[MODEL]).expect("ordinary abandon");
        let begun = boundary(&rig.store, |rows| rig.store.begin_shadow_generation_into(&[MODEL], rows));
        assert_eq!(begun, Ok(HashMap::from([(MODEL.to_string(), abandoned + 1)])), "{}", rig.case("allocation"));
        assert_eq!(
            rig.registry(MODEL),
            Some(Reg { serving: 0, shadow: Some(abandoned + 1), state: Some("building".to_string()) }),
            "{}",
            rig.case("registry")
        );
        rig.add(&inputs(MODEL, "after", 310, 1));
        assert_eq!(rig.generation_of(MODEL, "after-0"), Some(abandoned + 1), "{}", rig.case("routing"));
    }
}

/// A begin into that rolls back leaves no cached shadow: the next ordinary write lands at
/// the serving generation and no shadow is reported.
#[test]
fn rolled_back_begin_into_leaves_no_cached_shadow() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let outcome: Result<(), SynapseKitError> = boundary(&rig.store, |rows| {
            rig.store.begin_shadow_generation_into(&[MODEL], rows)?;
            Err(caller_abort())
        });
        assert_eq!(outcome, Err(caller_abort()), "{}", rig.case("the body's error"));
        rig.add(&inputs(MODEL, "after", 320, 1));
        assert_eq!(rig.generation_of(MODEL, "after-0"), Some(0), "{}", rig.case("serving route"));
        assert!(rig.store.building_shadow_generations().expect("building").is_empty(), "{}", rig.case("building"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), 0, "{}", rig.case("peak"));
    }
}
