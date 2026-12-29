// codechi:test rit
// G2: a nearer pending vague item does not shadow the farther active fold
// target.

use std::collections::BTreeSet;

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use locus_kit::adjectives::State;
use locus_kit::drawer_operational::DrawerFeatureFlags;

use super::support::{
    capture_sweep_drawer, fingerprint_sweep_estate, open_sweep_estate, DAY, FIRST_SWEEP,
    SWEEP_BODY, SWEEP_NOW, VAGUE,
};

#[test]
fn nearer_pending_vague_does_not_shadow_active_target() {
    use genius_locus_kit::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID;
    use substrate_types::Fingerprint256;

    let (coord, handle, storage) = open_sweep_estate();
    let mut source_ids = BTreeSet::new();
    for _ in 0..3 {
        source_ids.insert(capture_sweep_drawer(
            &coord, &handle, &storage, SWEEP_BODY, SWEEP_NOW, 0, 0,
        ));
    }
    fingerprint_sweep_estate(&coord, &handle, FIRST_SWEEP - DAY);
    let mut config = ConsolidationConfig {
        hamming_ceiling: Some(0),
        ..ConsolidationConfig::default()
    };
    let made = coord.consolidation_sweep_report(&handle, FIRST_SWEEP, &config, None).unwrap();
    assert_eq!(made.new_vague_items, 1, "fixture needs a real vague item with three constituents");
    let estate = coord.estate_for(&handle).unwrap();
    let active = estate.all_drawers().unwrap().into_iter()
        .find(|d| (d.operational_bitmap & VAGUE) != 0).unwrap();
    let pending_id = capture_sweep_drawer(
        &coord, &handle, &storage, SWEEP_BODY, SWEEP_NOW, 1, active.operational_bitmap,
    );
    let candidate_id = capture_sweep_drawer(
        &coord, &handle, &storage, SWEEP_BODY, SWEEP_NOW, 0, 0,
    );

    // Shared cross-port vector: C=P=[1,0,0,0], A=[3,0,0,0]. Distances
    // are strictly ordered (0 < 1), and both targets are within ceiling 1.
    let near = Fingerprint256::new(1, 0, 0, 0);
    let far = Fingerprint256::new(3, 0, 0, 0);
    assert_eq!(near.zip4(&near, |a, b| a ^ b).popcount(), 0);
    assert_eq!(near.zip4(&far, |a, b| a ^ b).popcount(), 1);
    let vectors = coord.vector_store_for(&handle).unwrap();
    for (id, fingerprint) in [(&candidate_id, near), (&pending_id, near), (&active.id, far)] {
        vectors.add_vector(id, &fingerprint, DISTILLATION_LANE_MODEL_ID, "1", FIRST_SWEEP).unwrap();
    }
    config.hamming_ceiling = Some(1);
    let at = FIRST_SWEEP + 91 * DAY;
    let pending = estate.all_drawers().unwrap().into_iter().find(|d| d.id == pending_id).unwrap();
    assert!((pending.operational_bitmap & VAGUE) != 0 && pending.state() == State::Pending);
    assert_eq!(active.state(), State::Active);
    let pool_ids: BTreeSet<String> = estate.all_drawers().unwrap().into_iter()
        .filter(|d| d.is_currently_believed()
            && d.filed_at <= at - config.minimum_age_seconds * 1000
            && (d.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE) == 0
            && ((d.operational_bitmap & VAGUE) == 0 || d.vague_level() < config.vague_level_cap))
        .map(|d| d.id).collect();
    assert_eq!(pool_ids, BTreeSet::from([active.id.clone(), pending_id.clone(), candidate_id.clone()]),
        "both vague items and the candidate must be pooled");

    let report = coord.consolidation_sweep_report(&handle, at, &config, None).unwrap();
    assert_eq!(report.fold_ins, 1, "the farther active target must receive exactly one fold-in");
    assert_eq!(report.fold_in_rejections, 0);
    assert_eq!(report.new_vague_items, 0);
    let after = estate.all_drawers().unwrap();
    assert_eq!(after.iter().find(|d| d.id == pending_id).unwrap(), &pending,
        "the nearer pending vague item must be unchanged");
    assert_eq!(after.iter().find(|d| d.id == active.id).unwrap().state(), State::Superseded,
        "the fold must replace A, not P");
    let replacement = after.iter().find(|d| (d.operational_bitmap & VAGUE) != 0
        && d.state() == State::Active && d.id != pending_id && d.id != active.id).unwrap();
    assert_eq!(replacement.lineage_id, active.lineage_id);
    source_ids.insert(candidate_id);
    let constituent_ids: BTreeSet<String> = estate.constituent_ids_for_vague_item(&replacement.id).unwrap().into_iter().collect();
    assert_eq!(constituent_ids, source_ids);
}
