// codechi:test zit
//! Commit effects on routing: session payloads route to the generation the session
//! left serving or building.

use super::*;

/// After an in-session abandon, a session payload routes to serving: it counts no shadow
/// bytes and an immediate resident publish serves it, with receipt held.
#[test]
fn payload_after_in_session_abandon_routes_to_serving() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 700, 2);
        rig.begin(MODEL);
        // Hold shadow receipts so they do not give the subscribed worker row-read work before the boundary.
        rig.gate.hold();
        rig.add(&inputs(MODEL, "shadow", 710, 2));
        boundary(&rig.store, |rows| {
            rig.store.abandon_shadow_generation_into(&[MODEL], rows)?;
            rig.store.add_payloads_into(&inputs(MODEL, "after-abandon", 720, 1), rows)
        })
        .expect("boundary commits");
        assert_eq!(rig.generation_of(MODEL, "after-abandon-0"), Some(0), "{}", rig.case("serving generation"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), 0, "{}", rig.case("no shadow credit"));
        rig.store.publish_resident_index().expect("resident publish");
        assert_eq!(rig.top(MODEL, 720), Some(("after-abandon-0".to_string(), 0, 0)), "{}", rig.case("served"));
    }
}

/// After an in-session registry publish, a session payload routes to the new serving
/// generation: no shadow credit, and an immediate resident publish serves it.
#[test]
fn payload_after_in_session_publish_routes_to_new_serving() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 800, 2);
        let building = rig.begin(MODEL);
        // Hold shadow receipts so they do not give the subscribed worker row-read work before the boundary.
        rig.gate.hold();
        rig.add(&inputs(MODEL, "shadow", 810, 2));
        let peak = rig.store.peak_shadow_storage_bytes(MODEL);
        assert_eq!(peak, binary_bytes(2), "{}", rig.case("setup peak"));
        boundary(&rig.store, |rows| {
            rig.store.publish_shadow_registry_into(&[MODEL], rows)?;
            rig.store.add_payloads_into(&inputs(MODEL, "after-publish", 820, 1), rows)
        })
        .expect("boundary commits");
        assert_eq!(rig.generation_of(MODEL, "after-publish-0"), Some(building), "{}", rig.case("new serving"));
        assert_eq!(rig.store.serving_generation(MODEL), Ok(building), "{}", rig.case("serving generation"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), peak, "{}", rig.case("peak unchanged"));
        rig.store.publish_resident_index().expect("resident publish");
        assert_eq!(rig.top(MODEL, 820), Some(("after-publish-0".to_string(), 0, building)), "{}", rig.case("served"));
        assert!(rig.served(MODEL).iter().all(|(_, g)| *g == building), "{}", rig.case("old rows retired"));
    }
}
