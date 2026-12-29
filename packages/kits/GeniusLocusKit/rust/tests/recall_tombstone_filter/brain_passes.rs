// codechi:test rit
use std::collections::BTreeSet;
use engram_lib::Engram;
use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::DrawerFeatureFlags;

use super::support::{NOW, DAY, provision_glk_estate, frame, tombstone};

// MARK: - Brain passes

/// `associate_sweep` neither probes a tombstoned drawer nor pairs a live one
/// with it.
#[test]
fn associate_sweep_skips_tombstoned_drawer() {
    let (coord, handle, storage) = provision_glk_estate();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let mut ids = Vec::new();
    for body in ["alpha planted", "beta planted", "gamma planted"] {
        let drawer = coord.capture(&handle, frame(body, "tombstone-filter"), NOW).expect("capture");
        store.add_vector(&drawer.id, &Engram::ZERO, "minilm-v6", "v1", NOW).expect("add_vector");
        ids.push(drawer.id);
    }
    tombstone(&ids[0], &storage);

    coord.associate_sweep(&handle, None, NOW).expect("associate_sweep");
    let pairs: Vec<(String, String)> = coord
        .recall_associations(&handle)
        .expect("associations")
        .into_iter()
        .filter_map(|a| Some((a.source_drawer_id?, a.target_drawer_id?)))
        .collect();
    assert!(!pairs.is_empty(), "the two live drawers still pair");
    assert!(
        !pairs.iter().any(|(s, t)| *s == ids[0] || *t == ids[0]),
        "no association touches the tombstoned drawer: {pairs:?}"
    );
}

/// The contradiction hunt neither probes a tombstoned drawer nor screens a
/// pair with it.
#[test]
fn contradiction_hunt_skips_tombstoned_drawer() {
    let (coord, handle, storage) = provision_glk_estate();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let mut ids = Vec::new();
    for body in ["the meeting is on monday", "the meeting is on tuesday"] {
        let drawer = coord.capture(&handle, frame(body, "tombstone-filter"), NOW).expect("capture");
        store.add_vector(&drawer.id, &Engram::ZERO, "minilm-v6", "v1", NOW).expect("add_vector");
        ids.push(drawer.id);
    }
    // The probe sample also holds the wing-hint drawers provisioning seeds, so
    // the counts are compared before and after rather than pinned.
    let before = coord.hunt_contradictions(&handle, "minilm-v6", 50, None, 64, NOW).expect("hunt");
    assert!(before.pairs_screened >= 1, "the planted pair is screened");

    tombstone(&ids[0], &storage);
    let after = coord.hunt_contradictions(&handle, "minilm-v6", 50, None, 64, NOW).expect("hunt");
    assert_eq!(after.probes_scanned + 1, before.probes_scanned, "a tombstoned drawer is not a probe");
    assert!(after.pairs_screened < before.pairs_screened,
        "the pair with the tombstoned drawer is no longer screened");
}

const CLUSTER_BODIES: [&str; 4] = [
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
    "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
];

/// Capture the cluster and write every drawer's structural fingerprint at epoch milliseconds.
pub(super) fn fingerprinted_cluster(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    let mut ids = Vec::new();
    for (i, body) in CLUSTER_BODIES.iter().enumerate() {
        ids.push(coord.capture(handle, frame(body, "inbox"), NOW + i as i64 * 1000).expect("capture").id);
    }
    let estate = coord.estate_for(handle).expect("estate");
    for d in estate.all_drawers().expect("all_drawers") {
        coord.write_structural_fingerprint(handle, &d.id, &d.content, NOW).expect("fingerprint");
    }
    ids
}

/// The consolidation sweep clusters only live content: a tombstoned member's
/// fingerprint is neither clustered nor a neighbour, so the vague item it
/// produces names the three live members only.
#[test]
fn consolidation_clusters_only_live_content() {
    let (coord, handle, storage) = provision_glk_estate();
    let ids = fingerprinted_cluster(&coord, &handle);
    tombstone(&ids[0], &storage);

    let produced = coord
        .consolidation_sweep(&handle, NOW + 91 * DAY, &ConsolidationConfig::default(), None)
        .expect("consolidation sweep");
    assert_eq!(produced, 1);
    let full = coord.vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32).expect("vague");
    let got: BTreeSet<&str> = full.constituents.iter().map(|d| d.id.as_str()).collect();
    let want: BTreeSet<&str> = ids[1..].iter().map(String::as_str).collect();
    assert_eq!(got, want, "the tombstoned member is not a constituent");
}

/// `vague_recall` drops a tombstoned vague item from its hop-1 lane probe.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn vague_recall_drops_tombstoned_vague_item() {
    let (coord, handle, storage) = provision_glk_estate();
    fingerprinted_cluster(&coord, &handle);
    coord
        .consolidation_sweep(&handle, NOW + 91 * DAY, &ConsolidationConfig::default(), None)
        .expect("consolidation sweep");
    let before = coord.vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32).expect("vague");
    let vague = before.vague_hits.first().expect("a vague hit").clone();
    assert_ne!(vague.operational_bitmap & DrawerFeatureFlags::IS_VAGUE, 0);

    tombstone(&vague.id, &storage);
    let after = coord.vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32).expect("vague");
    assert!(
        !after.vague_hits.iter().any(|d| d.id == vague.id),
        "a tombstoned vague item is not a hop-1 hit"
    );
}
