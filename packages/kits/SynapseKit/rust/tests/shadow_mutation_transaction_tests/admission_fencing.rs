// codechi:test zit
//! The admission controller's fences: readers that would cache are fenced, and
//! eviction runs inside a boundary.

use super::*;

/// The extension readers and the registry reader that would cache an absent row are fenced
/// during a boundary. After it commits a begin, an ordinary write routes to the new shadow:
/// no reader cached the pre-commit "no shadow" answer.
#[test]
fn negative_cache_and_extension_readers_are_fenced() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        let mut seen = Vec::new();
        let begun = boundary(&rig.store, |rows| {
            seen = std::thread::scope(|scope| {
                scope
                    .spawn(|| {
                        let mut reads = extension_reads(&rig);
                        reads.push(("serving_generation", rig.store.serving_generation(MODEL).map(drop)));
                        reads
                    })
                    .join()
                    .expect("reader thread")
            });
            rig.store.begin_shadow_generation_into(&[MODEL], rows)
        });
        for (name, result) in &seen {
            assert_busy(result, &rig.case(name));
        }
        assert_eq!(begun, Ok(HashMap::from([(MODEL.to_string(), 1)])), "{}", rig.case("begin committed"));
        rig.add(&inputs(MODEL, "after", 90, 1));
        assert_eq!(rig.generation_of(MODEL, "after-0"), Some(1), "{}", rig.case("write routes to the shadow"));
        assert_eq!(rig.store.serving_generation(MODEL), Ok(0), "{}", rig.case("serving"));
    }
}

/// Eviction (infallible, unadmitted) runs inside a boundary on the body thread without
/// blocking, and the float lane answers the same after commit.
#[test]
fn eviction_during_boundary() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.add(&float_inputs(MODEL, "float", 0, 8));
        let query = float_vector(3);
        let hits = |rig: &Rig| -> Vec<String> {
            rig.store
                .find_nearest_float(&query, MODEL, 3, FloatMetric::Cosine)
                .expect("float query")
                .into_iter()
                .map(|hit| hit.item_id)
                .collect()
        };
        let before = hits(&rig);
        assert!(rig.store.float_index_resident(MODEL), "{}", rig.case("float lane built"));
        let mut resident = None;
        boundary(&rig.store, |rows| {
            rig.store.evict_float_indices();
            resident = Some(rig.store.float_index_resident(MODEL));
            rig.store.begin_shadow_generation_into(&[OTHER_MODEL], rows).map(drop)
        })
        .expect("boundary commits");
        assert_eq!(resident, Some(false), "{}", rig.case("eviction ran inside the boundary"));
        assert_eq!(hits(&rig), before, "{}", rig.case("float answers after commit"));
    }
}
