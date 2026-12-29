// codechi:test rit
// MARK: - G1: hop-1 vague recall

use std::collections::BTreeSet;

use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{
    assert_live_set, cluster_a, provisioned, raws, seed, set_drawer_bitmaps, NOW, QUERY, VAGUE,
};

/// Control: a normal (raw 0, sensitivity 0) vague drawer whose text is the
/// query surfaces as a hit. Proves the vector lane reaches `vague_recall`.
#[test]
fn g1_control_active_vague_drawer_surfaces_as_hop1_hit() {
    let (coord, handle, storage) = provisioned("g1-control");
    let id = seed(&coord, &handle, &storage, QUERY, 0, VAGUE);
    let written = coord.write_structural_fingerprint(&handle, &id, QUERY, NOW).expect("fingerprint");
    assert!(written, "control: the structural fingerprint lane must accept the seeded drawer");
    let result = coord.vague_recall(&handle, QUERY, 64, 0, 0).expect("vague recall");
    assert!(
        result.vague_hits.iter().any(|d| d.id == id),
        "control: an active vague drawer must surface; the vague lane is dark"
    );
}

/// G1 hop-1 hits: a vague drawer at sensitivity 0 surfaces iff its raw is Cluster A.
#[test]
fn g1_hop1_vague_hits_are_exactly_cluster_a() {
    let (coord, handle, storage) = provisioned("g1-hits");
    let id = seed(&coord, &handle, &storage, QUERY, 0, VAGUE);
    let mut observed = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &id, r, VAGUE);
        let written = coord.write_structural_fingerprint(&handle, &id, QUERY, NOW).expect("fingerprint");
        assert!(written, "raw {r}: the fingerprint lane must accept the seeded drawer");
        let result = coord.vague_recall(&handle, QUERY, 64, 0, 0).expect("vague recall");
        if result.vague_hits.iter().any(|d| d.id == id) {
            observed.insert(r);
        }
    }
    assert_live_set("G1 hop-1 vague hits", &observed, &cluster_a());
}

/// G1 withheld count is exactly one for Cluster A at Restricted/Secret tiers,
/// and zero otherwise. Nonzero-count sets are Cluster A at tiers 32/48 and empty
/// at Normal/Elevated tiers 0/16; non-live raws are never primary candidates.
#[test]
fn g1_hop1_withheld_count_is_exactly_cluster_a() {
    let (coord, handle, storage) = provisioned("g1-withheld");
    let id = seed(&coord, &handle, &storage, QUERY, 0, VAGUE);
    for sensitivity in [
        AdjectiveSensitivity::Normal,
        AdjectiveSensitivity::Elevated,
        AdjectiveSensitivity::Restricted,
        AdjectiveSensitivity::Secret,
    ] {
        let tier = sensitivity.raw_value();
        let mut observed = BTreeSet::new();
        for r in raws() {
            set_drawer_bitmaps(&storage, &id, r | (tier << 6), VAGUE);
            let written = coord.write_structural_fingerprint(&handle, &id, QUERY, NOW).expect("fingerprint");
            assert!(written, "raw {r}: the fingerprint lane must accept the seeded drawer");
            let result = coord.vague_recall(&handle, QUERY, 64, 0, 0)
                .unwrap_or_else(|error| panic!("raw {r}, tier {tier}: vague recall failed: {error:?}"));
            let expected = if tier >= AdjectiveSensitivity::Restricted.raw_value() && cluster_a().contains(&r) { 1 } else { 0 };
            assert_eq!(
                result.withheld_by_sensitivity, expected,
                "raw {r}, tier {tier}: expected withheld count {expected}, got {}",
                result.withheld_by_sensitivity,
            );
            if result.withheld_by_sensitivity > 0 {
                observed.insert(r);
            }
        }
        let expected = if tier >= AdjectiveSensitivity::Restricted.raw_value() { cluster_a() } else { BTreeSet::new() };
        assert_live_set(&format!("G1 hop-1 withheld by sensitivity at tier {tier}"), &observed, &expected);
    }
}
