// codechi:test rit
//! moot_lens_contradiction object order across stored milliseconds and pre-epoch residue.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};

use aria_mcp::estate_registry::EstateRegistry;

/// Two facts whose stored i64 milliseconds differ by exactly one. The sort must
/// put the earlier fact first regardless of the object string.
///
/// The earlier fact carries "zeta" (alphabetically later); the later fact carries
/// "alpha" (alphabetically earlier). Without time-order dominance the result would
/// be reversed.
///
/// These i64 values are the fixture for the instants 1_400_000_000.002 and
/// 1_400_000_000.003 seconds, both integral-millisecond values that survive an
/// ISO 8601 round trip unchanged.
#[test]
fn contradiction_objects_order_by_time_when_stored_milliseconds_differ() {
    use locus_kit::kg_fact::KGFactOrigin;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // 1_400_000_000_002 and 1_400_000_000_003 differ by exactly 1 ms, matching
    // the shared fixture at 1_400_000_000.002 and 1_400_000_000.003 seconds.
    {
        let coord = session.coord.lock().unwrap();
        coord.add_kg_fact_with_origin(
            &session.default.handle,
            "time-order-subject",
            "time-order-pred",
            "zeta",
            "",
            &KGFactOrigin::default(),
            1_400_000_000_002_i64,
        )
        .expect("add_kg_fact_with_origin must succeed");
        coord.add_kg_fact_with_origin(
            &session.default.handle,
            "time-order-subject",
            "time-order-pred",
            "alpha",
            "",
            &KGFactOrigin::default(),
            1_400_000_000_003_i64,
        )
        .expect("add_kg_fact_with_origin must succeed");
    }

    let result = session
        .call("moot_lens_contradiction", &args![])
        .expect("moot_lens_contradiction must succeed");
    assert!(
        is_success(&result),
        "lens_contradiction must succeed; got: {result:?}"
    );

    let groups = selected_data(&result)["conflictingFacts"]
        .as_array()
        .expect("conflictingFacts must be an array");
    assert_eq!(groups.len(), 1, "exactly one conflicting group; got: {groups:?}");

    let objects: Vec<&str> = groups[0]["objects"]
        .as_array()
        .expect("objects must be an array")
        .iter()
        .map(|v| v.as_str().expect("object must be a string"))
        .collect();
    // Time order: "zeta" at _002 before "alpha" at _003, despite "alpha" < "zeta".
    assert_eq!(
        objects,
        vec!["zeta", "alpha"],
        "time order must dominate when stored milliseconds differ; got: {objects:?}"
    );
}

/// Two facts filed at the same i64 millisecond. The UTF-8 byte-order tie-break
/// must decide the order.
///
/// The shared fixture files "zeta" at an exact millisecond and "alpha" at a
/// sub-ms offset that rounds to the same stored text; both land at one i64
/// millisecond. Both ports assert that UTF-8 byte order decides.
#[test]
fn contradiction_objects_tie_break_when_stored_texts_identical() {
    use locus_kit::kg_fact::KGFactOrigin;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // Both facts at the same i64 ms; the tie-break must fire.
    let pinned_ms: i64 = 1_400_000_000_002;
    {
        let coord = session.coord.lock().unwrap();
        for object in &["zeta", "alpha"] {
            coord.add_kg_fact_with_origin(
                &session.default.handle,
                "tie-break-subject",
                "tie-break-pred",
                object,
                "",
                &KGFactOrigin::default(),
                pinned_ms,
            )
            .expect("add_kg_fact_with_origin must succeed");
        }
    }

    let result = session
        .call("moot_lens_contradiction", &args![])
        .expect("moot_lens_contradiction must succeed");
    assert!(
        is_success(&result),
        "lens_contradiction must succeed; got: {result:?}"
    );

    let groups = selected_data(&result)["conflictingFacts"]
        .as_array()
        .expect("conflictingFacts must be an array");
    assert_eq!(groups.len(), 1, "exactly one conflicting group; got: {groups:?}");

    let objects: Vec<&str> = groups[0]["objects"]
        .as_array()
        .expect("objects must be an array")
        .iter()
        .map(|v| v.as_str().expect("object must be a string"))
        .collect();
    // Same ms: UTF-8 byte order decides. "alpha" (0x61) < "zeta" (0x7A).
    assert_eq!(
        objects,
        vec!["alpha", "zeta"],
        "UTF-8 tie-break must decide when stored milliseconds are identical; got: {objects:?}"
    );
}

/// Discriminates round-nearest from floor for the pre-epoch pair that exercises
/// the sort key.
///
/// The shared fixture files facts at -1.0004 s and -1.0 s; both persist to -1000 ms
/// under round-nearest. Both facts are filed at -1000 ms here, since
/// the API takes i64 milliseconds directly.
///
/// "zeta" is filed first so insertion order cannot produce the expected result.
///
/// What each sort-key expression gives:
///   floor  -> floor(-1000.4) = -1001 and floor(-1000.0) = -1000
///            different keys, time order, ["zeta", "alpha"]  (WRONG)
///   round  -> -1000 and -1000, equal keys, UTF-8 tie-break, ["alpha", "zeta"] (RIGHT)
#[test]
fn contradiction_objects_pre_epoch_sub_millisecond_residue_ties_at_the_persisted_millisecond() {
    use locus_kit::kg_fact::KGFactOrigin;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // Both facts at -1000 ms: the persisted form of -1.0004 s and -1.0 s under
    // round-nearest.
    // "zeta" is filed first so insertion order cannot produce ["alpha", "zeta"].
    {
        let coord = session.coord.lock().unwrap();
        coord.add_kg_fact_with_origin(
            &session.default.handle,
            "pre-epoch-residue-tie-subject",
            "pre-epoch-residue-tie-pred",
            "zeta",
            "",
            &KGFactOrigin::default(),
            -1000_i64,
        )
        .expect("add_kg_fact_with_origin must succeed");
        coord.add_kg_fact_with_origin(
            &session.default.handle,
            "pre-epoch-residue-tie-subject",
            "pre-epoch-residue-tie-pred",
            "alpha",
            "",
            &KGFactOrigin::default(),
            -1000_i64,
        )
        .expect("add_kg_fact_with_origin must succeed");
    }

    let result = session
        .call("moot_lens_contradiction", &args![])
        .expect("moot_lens_contradiction must succeed");
    assert!(
        is_success(&result),
        "lens_contradiction must succeed; got: {result:?}"
    );

    let groups = selected_data(&result)["conflictingFacts"]
        .as_array()
        .expect("conflictingFacts must be an array");
    assert_eq!(groups.len(), 1, "exactly one conflicting group; got: {groups:?}");

    let objects: Vec<&str> = groups[0]["objects"]
        .as_array()
        .expect("objects must be an array")
        .iter()
        .map(|v| v.as_str().expect("object must be a string"))
        .collect();
    // Both facts at -1000 ms: UTF-8 byte order decides.
    // "alpha" (0x61) < "zeta" (0x7A), so ["alpha", "zeta"].
    assert_eq!(
        objects,
        vec!["alpha", "zeta"],
        "pre-epoch facts tied at -1000 ms must sort by UTF-8 byte order; got: {objects:?}"
    );
}
