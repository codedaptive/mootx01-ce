// codechi:test zit
//! `consolidate_transactionally` stamps each `_consolidated_from` tunnel with the max sensitivity.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;

use super::support::*;

// ─── Test 1: consolidate_transactionally — tunnel stamps ─────────────────────

/// `_consolidated_from` tunnels carry max(vague, constituent) sensitivity
/// (§D.1). Each tunnel is checked individually:
/// - vague=Elevated, constituent=Normal  → max = Elevated
/// - vague=Elevated, constituent=Elevated → max = Elevated
/// - vague=Elevated, constituent=Secret  → max = Secret
#[test]
fn consolidate_transactionally_tunnel_carries_max_sensitivity() {
    let store = new_store();

    // Three constituents: below-vague, equal, and above-vague sensitivity.
    let c_normal = constituent_drawer(AdjectiveSensitivity::Normal);
    let c_elevated = constituent_drawer(AdjectiveSensitivity::Elevated);
    let c_secret = constituent_drawer(AdjectiveSensitivity::Secret);

    store.add_drawer(&c_normal, NOW).expect("add c_normal");
    store.add_drawer(&c_elevated, NOW).expect("add c_elevated");
    store.add_drawer(&c_secret, NOW).expect("add c_secret");

    // Vague drawer: Elevated sensitivity. It is the floor for each tunnel: a
    // Normal constituent's tunnel is raised to Elevated.
    let vague = vague_drawer(AdjectiveSensitivity::Elevated);
    let vague_id = vague.id.clone();
    let constituent_ids: Vec<&str> = vec![&c_normal.id, &c_elevated.id, &c_secret.id];

    store
        .consolidate_transactionally(&vague, &constituent_ids, "newton", NOW)
        .expect("consolidate_transactionally");

    let all_tunnels = store.all_tunnels().expect("all_tunnels");

    // Verify the three _consolidated_from tunnels.
    let check = |constituent_id: &str, expected: AdjectiveSensitivity| {
        let tid = cf_tunnel_id(&vague_id, constituent_id);
        let t = all_tunnels
            .iter()
            .find(|t| t.id == tid)
            .unwrap_or_else(|| panic!("_consolidated_from tunnel {} not found", tid));
        assert_eq!(
            t.adjective_sensitivity(),
            expected,
            "_consolidated_from:{}:{} expected {:?}, got {:?}",
            vague_id,
            constituent_id,
            expected,
            t.adjective_sensitivity()
        );
    };

    // max(Elevated=16, Normal=0)   = Elevated
    check(&c_normal.id, AdjectiveSensitivity::Elevated);
    // max(Elevated=16, Elevated=16) = Elevated
    check(&c_elevated.id, AdjectiveSensitivity::Elevated);
    // max(Elevated=16, Secret=48)  = Secret
    check(&c_secret.id, AdjectiveSensitivity::Secret);
}

/// When vague sensitivity exceeds every constituent, all tunnels carry the
/// vague tier.
#[test]
fn consolidate_transactionally_vague_is_floor_when_higher() {
    let store = new_store();

    // All constituents: Normal.
    let c1 = constituent_drawer(AdjectiveSensitivity::Normal);
    let c2 = constituent_drawer(AdjectiveSensitivity::Normal);
    let c3 = constituent_drawer(AdjectiveSensitivity::Normal);

    store.add_drawer(&c1, NOW).expect("add c1");
    store.add_drawer(&c2, NOW).expect("add c2");
    store.add_drawer(&c3, NOW).expect("add c3");

    // Vague: Secret — all tunnels must be floored at Secret.
    let vague = vague_drawer(AdjectiveSensitivity::Secret);
    let vague_id = vague.id.clone();
    let constituent_ids = vec![c1.id.as_str(), c2.id.as_str(), c3.id.as_str()];

    store
        .consolidate_transactionally(&vague, &constituent_ids, "newton", NOW)
        .expect("consolidate_transactionally");

    let all_tunnels = store.all_tunnels().expect("all_tunnels");

    for cid in &[&c1.id, &c2.id, &c3.id] {
        let tid = cf_tunnel_id(&vague_id, cid);
        let t = all_tunnels
            .iter()
            .find(|t| t.id == tid)
            .unwrap_or_else(|| panic!("tunnel {} not found", tid));
        assert_eq!(
            t.adjective_sensitivity(),
            AdjectiveSensitivity::Secret,
            "tunnel {} should be Secret (vague floor), got {:?}",
            tid,
            t.adjective_sensitivity()
        );
    }
}
