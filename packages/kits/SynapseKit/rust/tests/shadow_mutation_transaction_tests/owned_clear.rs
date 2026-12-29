// codechi:test zit
//! The owned-clear participant inside a session (S-288): it touches only the
//! expected building generation and refuses after an abandon and re-begin; a
//! caught refusal leaves the boundary committable.

use super::*;

/// Begin S+1, abandon, begin S+2: an owned clear of S+1 refuses with InvalidPayload and
/// S+2's rows and registry row are intact.
#[test]
fn clear_owned_refuses_after_abandon_and_rebegin() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let first = rig.begin(MODEL);
        rig.store.abandon_shadow_generation(&[MODEL]).expect("ordinary abandon");
        let second = rig.begin(MODEL);
        rig.add(&inputs(MODEL, "second", 300, 3));
        let mut cleared = None;
        let outcome = boundary(&rig.store, |rows| {
            cleared = Some(rig.store.clear_owned_shadow_generation_into(MODEL, first, rows));
            Ok(())
        });
        assert_eq!(outcome, Ok(()), "{}", rig.case("caught validation failure commits"));
        assert_invalid_payload(&cleared.expect("the body ran"), &rig.case("clear of the abandoned number"));
        assert_eq!(rig.items_at(MODEL, second), vec!["second-0", "second-1", "second-2"], "{}", rig.case("rows"));
        assert_eq!(
            rig.registry(MODEL),
            Some(Reg { serving: 0, shadow: Some(second), state: Some("building".to_string()) }),
            "{}",
            rig.case("registry")
        );
    }
}

/// A caught owned-clear validation failure does not poison the caller's transaction.
#[test]
fn caught_owned_clear_refusal_leaves_boundary_committable() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let building = rig.begin(MODEL);
        let outcome = boundary(&rig.store, |rows| {
            advance_token(rows, 7).map_err(store_unavailable)?;
            assert_eq!(
                rig.store.clear_owned_shadow_generation_into(MODEL, building + 1, rows),
                Err(SynapseKitError::InvalidPayload(
                    "expected generation is not the owned building shadow".to_string()
                )),
                "{}",
                rig.case("stale expected generation")
            );
            Ok(())
        });
        assert_eq!(outcome, Ok(()), "{}", rig.case("boundary commits"));
        assert_eq!(rig.token(), Some(7), "{}", rig.case("token is durable"));
    }
}

/// An owned clear deletes only the expected building generation's rows of its model and
/// returns their count; serving rows, other models, the registry and the peak are kept. A
/// clear naming another generation refuses.
#[test]
fn owned_clear_touches_only_expected_building() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.add(&inputs(MODEL, "serving", 400, 3));
        let building = rig.begin(MODEL);
        rig.add(&inputs(MODEL, "shadow", 410, 2));
        let other = rig.begin(OTHER_MODEL);
        rig.add(&inputs(OTHER_MODEL, "other", 420, 2));
        let (registry, peak) = (rig.registry(MODEL), rig.store.peak_shadow_storage_bytes(MODEL));
        let mut mismatched = None;
        let _ = boundary(&rig.store, |rows| {
            mismatched = Some(rig.store.clear_owned_shadow_generation_into(MODEL, building + 1, rows));
            Ok(())
        });
        assert_invalid_payload(&mismatched.expect("the body ran"), &rig.case("unexpected generation"));
        assert_eq!(rig.items_at(MODEL, building), vec!["shadow-0", "shadow-1"], "{}", rig.case("kept on refusal"));
        let cleared = boundary(&rig.store, |rows| rig.store.clear_owned_shadow_generation_into(MODEL, building, rows));
        assert_eq!(cleared, Ok(2), "{}", rig.case("deleted vector count"));
        assert_eq!(rig.items_at(MODEL, building), Vec::<String>::new(), "{}", rig.case("shadow rows"));
        assert_eq!(rig.items_at(MODEL, 0), vec!["serving-0", "serving-1", "serving-2"], "{}", rig.case("serving"));
        assert_eq!(rig.items_at(OTHER_MODEL, other), vec!["other-0", "other-1"], "{}", rig.case("other model"));
        assert_eq!(rig.registry(MODEL), registry, "{}", rig.case("registry unchanged"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), peak, "{}", rig.case("bytes kept"));
    }
}
