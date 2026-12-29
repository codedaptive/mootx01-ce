// codechi:test zit
use super::support::{assert_fail_loud, FakeStore};
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;

/// Force-test: a minimal store that does NOT override
/// `all_kg_facts_including_retired` must receive a `DatabaseUnavailable`
/// error rather than a silent empty-vec. This guards the math-provenance
/// gate: a missing impl must fail loud, not hide silently.
///
/// `FakeStore` overrides `read_manifest`, `set_meta`, `drawer_ids`, and the
/// two compile-required reads (`all_drawers`, `room_level_fingerprints`) —
/// it intentionally does NOT override `all_kg_facts_including_retired`, so it
/// exercises that method's trait default.
#[test]
fn all_kg_facts_including_retired_default_fails_loud_on_non_overriding_store() {
    let store = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    let err = store
        .all_kg_facts_including_retired()
        .expect_err("expected DatabaseUnavailable, got Ok");
    match err {
        LocusKitError::DatabaseUnavailable(msg) => {
            assert!(
                msg.contains("all_kg_facts_including_retired"),
                "error message should name the method; got: {msg}"
            );
        }
        other => panic!("expected DatabaseUnavailable, got {:?}", other),
    }
}

// -----------------------------------------------------------------
// Force-tests: every newly-gated read method must return
// DatabaseUnavailable on a non-overriding store.
//
// FakeStore overrides `read_manifest`, `set_meta`, `drawer_ids`, and the
// two compile-required reads (`all_drawers`, `room_level_fingerprints`);
// it intentionally does NOT override any of the methods below so each test
// exercises the trait default in isolation.
// Concrete stores (InMemory/SQLite/Postgres) all override every method
// and are covered by their own integration tests.
// -----------------------------------------------------------------

#[test]
fn get_meta_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_meta("any-key"), "get_meta");
}

#[test]
fn get_drawer_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_drawer("any-id"), "get_drawer");
}

#[test]
fn living_successor_in_lineage_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.living_successor_in_lineage("lineage-id", "excluding-id"),
        "living_successor_in_lineage",
    );
}

#[test]
fn drawers_in_wing_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.drawers_in_wing("wing-a"), "drawers_in_wing");
}

#[test]
fn drawers_in_wing_room_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.drawers_in_wing_room("wing-a", "room-b"),
        "drawers_in_wing_room",
    );
}

#[test]
fn drawers_by_source_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.drawers_by_source("file.txt"), "drawers_by_source");
}

// `all_drawers` is a REQUIRED trait method with no default (SDK ruling): a
// backend that omits it fails to COMPILE.

#[test]
fn get_tunnel_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_tunnel("t-id"), "get_tunnel");
}

#[test]
fn tunnels_from_wing_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.tunnels_from_wing("wing-a"), "tunnels_from_wing");
}

#[test]
fn tunnels_from_wing_room_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.tunnels_from_wing_room("wing-a", "room-b"),
        "tunnels_from_wing_room",
    );
}

#[test]
fn tunnels_to_wing_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.tunnels_to_wing("wing-a"), "tunnels_to_wing");
}

#[test]
fn all_tunnels_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.all_tunnels(), "all_tunnels");
}

#[test]
fn get_kg_fact_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_kg_fact("kg-id"), "get_kg_fact");
}

#[test]
fn kg_facts_for_drawer_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.kg_facts_for_drawer("d-id"), "kg_facts_for_drawer");
}

#[test]
fn get_proposal_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_proposal("p-id"), "get_proposal");
}

#[test]
fn proposals_for_target_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.proposals_for_target("row-id"), "proposals_for_target");
}

#[test]
fn get_association_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_association("a-id"), "get_association");
}

#[test]
fn associations_from_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.associations_from("wing-a", "room-b"), "associations_from");
}

#[test]
fn associations_to_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.associations_to("wing-a", "room-b"), "associations_to");
}
