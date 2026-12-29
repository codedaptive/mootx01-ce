// codechi:test rit
//! Scenarios 3 and 4: vague_recall hop-1 hides secret vague items and shows
//! elevated ones (§D.3 ceiling).

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::DrawerFeatureFlags;

use super::support::{capture_with_sensitivity, open_one, sweep, CLUSTER_BODIES, DAY, NOW};

// ── 3. Secret vague item invisible to vague_recall (§D.3) ────────────────

#[test]
fn vague_withheld_count_excludes_primary_secret_candidate() {
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;

    // Four secret items that cluster together.
    for (i, body) in CLUSTER_BODIES.iter().enumerate() {
        capture_with_sensitivity(&coord, &handle, body, AdjectiveSensitivity::Secret, NOW + i as i64 * 1000);
    }

    let produced = sweep(&coord, &handle, aged, &ConsolidationConfig::default());
    assert_eq!(produced, 1, "cluster must produce one vague item");

    // Verify the vague item is secret.
    let all = coord.all_drawers(&handle).expect("all drawers");
    let vague = all.iter().find(|d| (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0)
        .expect("vague drawer must exist");
    assert_eq!(
        vague.adjective_sensitivity(),
        AdjectiveSensitivity::Secret,
        "secret cluster must produce a .secret vague drawer"
    );

    // vague_recall must NOT return the secret vague item in hop-1 (§D.3 ceiling).
    let result = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 10, 5, 20)
        .expect("vague_recall");
    let has_secret_hit = result.vague_hits.iter()
        .any(|d| d.adjective_sensitivity() == AdjectiveSensitivity::Secret);
    assert!(
        !has_secret_hit,
        "vague_recall hop-1 must not surface .secret vague items (≤ .elevated ceiling)"
    );
    // Hop-2 constituents must not include secret items surfaced via hop-1 leakage.
    let has_secret_constituent_via_hop1 = result.constituents.iter()
        .any(|d| d.adjective_sensitivity() == AdjectiveSensitivity::Secret);
    assert!(
        !has_secret_constituent_via_hop1,
        "hop-2 must not surface .secret constituents via a .secret vague item (hop-1 gates)"
    );
    assert_eq!(result.withheld_by_sensitivity, 1,
        "only the secret hop-1 vague candidate counts; constituents do not");
}

// ── 4. Elevated vague item IS visible to vague_recall (§D.3) ─────────────

#[test]
fn elevated_vague_visible_to_vague_recall() {
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;

    for (i, body) in CLUSTER_BODIES.iter().enumerate() {
        capture_with_sensitivity(&coord, &handle, body, AdjectiveSensitivity::Elevated, NOW + i as i64 * 1000);
    }

    sweep(&coord, &handle, aged, &ConsolidationConfig::default());

    let result = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 10, 5, 20)
        .expect("vague_recall");
    let has_elevated_hit = result.vague_hits.iter()
        .any(|d| d.adjective_sensitivity() == AdjectiveSensitivity::Elevated);
    assert!(
        has_elevated_hit,
        "vague_recall hop-1 must surface .elevated vague items (≤ .elevated ceiling allows it)"
    );
}
