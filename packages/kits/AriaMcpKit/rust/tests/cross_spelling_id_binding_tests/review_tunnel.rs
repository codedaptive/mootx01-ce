// codechi:test rit
//! Review-tunnel endpoint gate: cross-spelled endpoints are read, gated by the
//! sensitivity ceiling, and a refused review writes nothing.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::frames::MutationKind;
use locus_kit::tunnel_operational::TunnelLifecycle;
use persistence_kit::types::TypedValue;

use super::support::*;

#[test]
fn review_tunnel_refuses_an_unreadable_endpoint_without_writing() {
    let session = session();
    let seed = file_seed(&session);
    let a = plant_swift_drawer(&session, &seed, A, "unreadable endpoint");
    plant_tunnel(&session, TUNNEL_1, Some(&a), Some(&seed), "tier3:value-divergence@test", TunnelLifecycle::Proposed);
    let before = session.default.store.get_tunnel(TUNNEL_1).expect("read tunnel").expect("tunnel");
    set_drawer_value(&session, &a, "lineageID", TypedValue::Text("not-a-lineage-uuid".to_owned()));
    assert!(session.default.store.get_drawer(&a).is_err(), "fixture endpoint point read must fail");
    let result = session.call("moot_review_tunnel", &args!["tunnel_id" => TUNNEL_1, "decision" => "endorse"]).expect("review dispatch");
    assert_mutation_unavailable(&result);
    assert_eq!(session.default.store.get_tunnel(TUNNEL_1).expect("read tunnel").expect("tunnel"), before);
}

#[test]
fn review_tunnel_accepts_an_in_ceiling_cross_spelled_endpoint() {
    let session = session();
    let seed = file_seed(&session);
    plant_swift_drawer(&session, &seed, A, "visible endpoint");
    plant_tunnel(&session, TUNNEL_1, Some(A), Some(&seed), "tier3:value-divergence@test", TunnelLifecycle::Proposed);
    let result = session.call("moot_review_tunnel", &args!["tunnel_id" => TUNNEL_1, "decision" => "endorse"]).expect("review dispatch");
    assert!(is_success(&result), "a visible cross-spelled endpoint must not be blanket-refused: {result}");
}

#[test]
fn review_tunnel_refuses_a_cross_spelled_endpoint_above_the_ceiling() {
    let now_ms: i64 = 1_700_000_000_000;
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "restricted endpoint");
    // The tunnel names A in the lowercase spelling while A is stored uppercase.
    plant_tunnel(&session, TUNNEL_1, Some(A), Some(&seed), "tier3:value-divergence@test", TunnelLifecycle::Proposed);

    // Raise A above the default Elevated ceiling after the tunnel exists.
    session
        .coord
        .lock()
        .expect("coord lock")
        .mutate_at(
            &session.default.handle,
            &stored_a,
            MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted),
            None,
            now_ms,
        )
        .expect("raise A to Restricted");
    assert_eq!(
        stored_drawer(&session, &stored_a).adjective_sensitivity(),
        AdjectiveSensitivity::Restricted,
        "fixture: A is stored Restricted"
    );
    let before = session.default.store.get_tunnel(TUNNEL_1).expect("read tunnel").expect("tunnel exists");
    // The tunnel's own tier must be within the ceiling, or gate part 1 refuses
    // and this test would prove nothing about the endpoint check.
    assert!(
        before.adjective_sensitivity().raw_value() <= AdjectiveSensitivity::Elevated.raw_value(),
        "fixture: the tunnel's own tier must be under the ceiling, got {:?}",
        before.adjective_sensitivity()
    );
    assert_eq!(before.source_drawer_id.as_deref(), Some(A), "fixture: the endpoint text is lowercase");

    let result = session
        .call("moot_review_tunnel", &args!["tunnel_id" => TUNNEL_1, "decision" => "endorse"])
        .expect("review_tunnel must dispatch");
    assert_mutation_unavailable(&result);
    let after = session.default.store.get_tunnel(TUNNEL_1).expect("read tunnel").expect("tunnel exists");
    assert_eq!(after, before, "a refused review must leave the tunnel unchanged");
}

#[test]
fn review_tunnel_refuses_an_endpoint_that_names_no_memory() {
    let session = session();
    let seed = file_seed(&session);
    plant_tunnel(&session, TUNNEL_1, Some(&seed), Some(MISSING), "tier3:value-divergence@test", TunnelLifecycle::Proposed);
    for spelling in [MISSING.to_owned(), upper(MISSING)] {
        assert!(
            session.default.store.get_drawer(&spelling).expect("read drawer").is_none(),
            "fixture: {spelling} names no memory"
        );
    }
    let before = session.default.store.get_tunnel(TUNNEL_1).expect("read tunnel").expect("tunnel exists");

    let result = session
        .call("moot_review_tunnel", &args!["tunnel_id" => TUNNEL_1, "decision" => "endorse"])
        .expect("review_tunnel must dispatch");
    assert_mutation_unavailable(&result);
    let after = session.default.store.get_tunnel(TUNNEL_1).expect("read tunnel").expect("tunnel exists");
    assert_eq!(after, before, "a refused review must leave the tunnel unchanged");
}
