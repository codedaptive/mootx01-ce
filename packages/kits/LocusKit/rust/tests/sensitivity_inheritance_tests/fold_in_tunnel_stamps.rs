// codechi:test zit
//! `fold_in_transactionally` stamps the supersedes and `_consolidated_from` tunnels.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;

use super::support::*;

// ─── Test 2: fold_in_transactionally — tunnel stamps ─────────────────────────

/// Return the `supersedes` tunnel ID: `supersedes:{v2_id}:{prior_vague_id}`.
fn supersedes_tunnel_id(v2_id: &str, prior_vague_id: &str) -> String {
    format!("supersedes:{}:{}", v2_id, prior_vague_id)
}

/// `fold_in_transactionally` stamps:
/// - the `supersedes` tunnel with max(v2, prior vague) sensitivity (here v2's,
///   the higher)
/// - each `_consolidated_from` tunnel with max(v2, constituent) sensitivity
#[test]
fn fold_in_transactionally_tunnel_stamps() {
    let store = new_store();

    // Three constituents: Normal, Elevated, Secret.
    let c_normal = constituent_drawer(AdjectiveSensitivity::Normal);
    let c_elevated = constituent_drawer(AdjectiveSensitivity::Elevated);
    let c_secret = constituent_drawer(AdjectiveSensitivity::Secret);

    store.add_drawer(&c_normal, NOW).expect("add c_normal");
    store.add_drawer(&c_elevated, NOW).expect("add c_elevated");
    store.add_drawer(&c_secret, NOW).expect("add c_secret");

    // Prior vague: Normal sensitivity. Add directly to store.
    let prior_vague = vague_drawer(AdjectiveSensitivity::Normal);
    store.add_drawer(&prior_vague, NOW).expect("add prior_vague");
    let prior_vague_id = prior_vague.id.clone();
    let shared_lineage = prior_vague.lineage_id; // v2 must share this

    // v2: Restricted sensitivity; shares lineage with prior vague.
    // fold_in_transactionally checks that vague_v2.lineage_id == prior_vague.lineage_id.
    let mut vague_v2 = vague_drawer(AdjectiveSensitivity::Restricted);
    vague_v2.lineage_id = shared_lineage;
    let v2_id = vague_v2.id.clone();

    let enlarged_ids = vec![
        c_normal.id.as_str(),
        c_elevated.id.as_str(),
        c_secret.id.as_str(),
    ];

    store
        .fold_in_transactionally(&vague_v2, &prior_vague_id, &enlarged_ids, "newton", NOW)
        .expect("fold_in_transactionally");

    let all_tunnels = store.all_tunnels().expect("all_tunnels");

    // supersedes tunnel: max(v2 = Restricted, prior = Normal) = Restricted.
    let sup_id = supersedes_tunnel_id(&v2_id, &prior_vague_id);
    let sup = all_tunnels
        .iter()
        .find(|t| t.id == sup_id)
        .unwrap_or_else(|| panic!("supersedes tunnel {} not found", sup_id));
    assert_eq!(
        sup.adjective_sensitivity(),
        AdjectiveSensitivity::Restricted,
        "supersedes tunnel must carry max(v2, prior) sensitivity (Restricted), got {:?}",
        sup.adjective_sensitivity()
    );

    // _consolidated_from tunnels: max(v2=Restricted, constituent).
    let check_cf = |constituent_id: &str, expected: AdjectiveSensitivity| {
        let tid = cf_tunnel_id(&v2_id, constituent_id);
        let t = all_tunnels
            .iter()
            .find(|t| t.id == tid)
            .unwrap_or_else(|| panic!("_consolidated_from tunnel {} not found", tid));
        assert_eq!(
            t.adjective_sensitivity(),
            expected,
            "_consolidated_from:{}:{} expected {:?}, got {:?}",
            v2_id,
            constituent_id,
            expected,
            t.adjective_sensitivity()
        );
    };

    // max(Restricted=32, Normal=0)    = Restricted
    check_cf(&c_normal.id, AdjectiveSensitivity::Restricted);
    // max(Restricted=32, Elevated=16) = Restricted
    check_cf(&c_elevated.id, AdjectiveSensitivity::Restricted);
    // max(Restricted=32, Secret=48)   = Secret
    check_cf(&c_secret.id, AdjectiveSensitivity::Secret);
}
