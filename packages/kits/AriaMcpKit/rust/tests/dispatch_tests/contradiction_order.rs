// codechi:test rit
//! moot_lens_contradiction object order within one filed instant and persisted millisecond.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};

use aria_mcp::estate_registry::EstateRegistry;

// ---------------------------------------------------------------------------
// Contradiction lens — deterministic object order within one filed instant
// ---------------------------------------------------------------------------

/// `moot_lens_contradiction` must emit objects inside each conflicting group in
/// filed_at-then-object-text order, not storage-insertion order.
///
/// Five facts share (subject="sort-test-subject", predicate="sort-test-pred") and
/// ONE identical filed_at. They are stored in non-sorted order
/// ("ähnlich", "zeta", "gamma", "beta", "alpha") so that the assertion goes
/// red without the sort. The expected order is UTF-8 byte order:
/// ["alpha", "beta", "gamma", "zeta", "ähnlich"]. "ä" has UTF-8 lead byte
/// 0xC3, so it sorts after all ASCII letters including "z" (0x7A). An
/// all-ASCII fixture cannot detect a cross-port ordering divergence because both
/// ports agree on ASCII; the non-ASCII object is load-bearing.
///
/// The test routes through `SelectedV2Session.call("moot_lens_contradiction", …)`
/// and asserts the camelCase wire payload so the full dispatch stack is exercised.
#[test]
fn contradiction_objects_sort_by_utf8_byte_order_within_one_filed_instant() {
    use locus_kit::kg_fact::KGFactOrigin;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // Pin a single filed_at (epoch-millis) so all five facts share the same
    // instant. The secondary sort by UTF-8 byte order breaks that tie.
    let pinned_at: i64 = 1_700_000_000_000;

    {
        let coord = session.coord.lock().unwrap();
        // Store in non-sorted order so the assertion goes red if the sort is
        // absent. "ähnlich" has UTF-8 lead byte 0xC3, so it sorts AFTER all
        // ASCII objects including "zeta" (lead byte 0x7A).
        for object in &["ähnlich", "zeta", "gamma", "beta", "alpha"] {
            coord.add_kg_fact_with_origin(
                &session.default.handle,
                "sort-test-subject",
                "sort-test-pred",
                object,
                "",
                &KGFactOrigin::default(),
                pinned_at,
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
    assert_eq!(
        objects,
        vec!["alpha", "beta", "gamma", "zeta", "ähnlich"],
        "objects within one filed instant must be sorted by UTF-8 byte order; got: {objects:?}"
    );
}

/// Two facts filed at the same persisted millisecond (sub-millisecond differences
/// collapse to one i64). Both ports assert the same emitted order from the same
/// persisted input; that is the parity claim.
#[test]
fn contradiction_objects_tie_within_one_persisted_millisecond() {
    use locus_kit::kg_fact::KGFactOrigin;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // The fixture times 1_700_000_000 and 1_700_000_000.0004 differ by 0.4 ms,
    // which collapses to the same i64 millisecond.
    // Filed so that "zeta" is inserted first and "alpha" second. The tie-break
    // must emit ["alpha", "zeta"].
    let pinned_at: i64 = 1_700_000_000_000;

    {
        let coord = session.coord.lock().unwrap();
        for object in &["zeta", "alpha"] {
            coord.add_kg_fact_with_origin(
                &session.default.handle,
                "ms-tie-subject",
                "ms-tie-pred",
                object,
                "",
                &KGFactOrigin::default(),
                pinned_at,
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
    assert_eq!(
        objects,
        vec!["alpha", "zeta"],
        "facts within one persisted millisecond must sort by UTF-8 byte order; got: {objects:?}"
    );
}

/// Discriminating pre-epoch test for the round-nearest vs. truncate-toward-zero distinction.
///
/// The discriminating pair is at -1.0006 and -1.0 seconds since epoch.
/// Under round-nearest: -1000.6 → -1001 and -1000.0 → -1000; they land in different
/// milliseconds and time order decides — "zeta" (at -1001) before "alpha" (at -1000).
/// Under truncate-toward-zero: both become -1000; the tie-break fires and
/// "alpha" < "zeta" (alphabetically), giving the wrong order.
///
/// This test files the same facts as their persisted i64 millisecond values
/// (-1001 and -1000), the persisted form of those instants under round-nearest.
/// Both ports therefore assert one ordering from one persisted input.
#[test]
fn contradiction_objects_order_by_persisted_millisecond_before_epoch() {
    use locus_kit::kg_fact::KGFactOrigin;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // -1001 is the round-nearest of (-1.0006 * 1000) = -1000.6; "zeta" is earlier.
    // -1000 is the round-nearest of (-1.0 * 1000) = -1000.0; "alpha" is later.
    // These are the persisted i64 millisecond values for the two instants.
    {
        let coord = session.coord.lock().unwrap();
        coord.add_kg_fact_with_origin(
            &session.default.handle,
            "pre-epoch-round-subject",
            "pre-epoch-round-pred",
            "zeta",
            "",
            &KGFactOrigin::default(),
            -1001_i64,
        )
        .expect("add_kg_fact_with_origin must succeed");
        coord.add_kg_fact_with_origin(
            &session.default.handle,
            "pre-epoch-round-subject",
            "pre-epoch-round-pred",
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
    // -1001 < -1000, so time order decides — "zeta" (earlier) before "alpha" (later).
    // Under truncate-toward-zero both would be -1000 and "alpha" would win the
    // tie-break: ["alpha", "zeta"], which is the wrong answer.
    assert_eq!(
        objects,
        vec!["zeta", "alpha"],
        "pre-epoch facts must sort by filed_at millisecond (earliest first); got: {objects:?}"
    );
}
