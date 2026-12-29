// codechi:test rit
//! Scenarios 1 and 2: a vague drawer carries its cluster's max tier, and a
//! fold-in never lowers it.

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::DrawerFeatureFlags;

use super::support::{
    capture_with_sensitivity, fingerprint_all, open_one, sweep, CLUSTER_BODIES, DAY, NOW,
};

// ── 1. Mixed-sensitivity cluster ──────────────────────────────────────────

#[test]
fn mixed_sensitivity_cluster_vague_carries_max() {
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;

    // Three normal + one restricted item that cluster together.
    for body in CLUSTER_BODIES.iter().take(3) {
        capture_with_sensitivity(&coord, &handle, body, AdjectiveSensitivity::Normal, NOW);
    }
    capture_with_sensitivity(&coord, &handle, CLUSTER_BODIES[3], AdjectiveSensitivity::Restricted, NOW + 1000);

    let produced = sweep(&coord, &handle, aged, &ConsolidationConfig::default());
    assert_eq!(produced, 1, "cluster must produce exactly one vague item");

    // The vague drawer must carry .restricted (max of normal and restricted).
    let all = coord.all_drawers(&handle).expect("all drawers");
    let vague = all.iter().find(|d| (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0)
        .expect("vague drawer must exist");
    assert_eq!(
        vague.adjective_sensitivity(),
        AdjectiveSensitivity::Restricted,
        "vague drawer must carry .restricted (max over constituents)"
    );
}

#[test]
fn all_normal_cluster_vague_stays_normal() {
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;

    for (i, body) in CLUSTER_BODIES.iter().enumerate() {
        capture_with_sensitivity(&coord, &handle, body, AdjectiveSensitivity::Normal, NOW + i as i64 * 1000);
    }

    let produced = sweep(&coord, &handle, aged, &ConsolidationConfig::default());
    assert_eq!(produced, 1);

    let all = coord.all_drawers(&handle).expect("all drawers");
    let vague = all.iter().find(|d| (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0)
        .expect("vague drawer must exist");
    assert_eq!(
        vague.adjective_sensitivity(),
        AdjectiveSensitivity::Normal,
        "all-normal cluster must produce a .normal vague drawer"
    );
}

// ── 2. Fold-in monotone ceiling ───────────────────────────────────────────

#[test]
fn fold_in_monotone_ceiling_does_not_lower_tier() {
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;

    // Initial cluster: 3 normal + 1 restricted → vague at restricted.
    for body in CLUSTER_BODIES.iter().take(3) {
        capture_with_sensitivity(&coord, &handle, body, AdjectiveSensitivity::Normal, NOW);
    }
    capture_with_sensitivity(&coord, &handle, CLUSTER_BODIES[3], AdjectiveSensitivity::Restricted, NOW + 1000);

    sweep(&coord, &handle, aged, &ConsolidationConfig::default());

    // A fifth NORMAL item arrives and folds in.
    let fifth = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria confirmed the Falcon rollout checklist.";
    capture_with_sensitivity(&coord, &handle, fifth, AdjectiveSensitivity::Normal, aged + 1000);
    fingerprint_all(&coord, &handle, aged + 3_600_000);

    let mut fold_config = ConsolidationConfig::default();
    fold_config.hamming_ceiling = Some(90);
    let report = coord
        .consolidation_sweep_report(&handle, aged + 92 * DAY, &fold_config, None)
        .expect("fold sweep report");
    assert_eq!(report.fold_ins, 1, "fifth item must fold into existing vague item");

    // The v2 vague drawer must still carry .restricted — fold-in must not lower tier.
    let all = coord.all_drawers(&handle).expect("all drawers");
    let active_vague: Vec<_> = all.iter()
        .filter(|d| {
            (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0
                && d.state() != locus_kit::adjectives::State::Superseded
        })
        .collect();
    let v2 = active_vague.first().expect("one active vague version must exist");
    assert_eq!(
        v2.adjective_sensitivity(),
        AdjectiveSensitivity::Restricted,
        "fold-in into a restricted vague item must not lower the tier below .restricted"
    );
}
