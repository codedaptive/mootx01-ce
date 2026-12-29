// codechi:test rit
// MARK: - G2: consolidation sweep (vague fold targets)
// Past 150 lines: G2's fold fixture and sweep helpers (about 140 lines) serve only the G2 tests in
// this file.

use std::collections::BTreeSet;
use std::sync::Arc;

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer::Drawer;
use persistence_kit::storage::Storage;

use super::support::{
    assert_live_set, capture_sweep_drawer, fingerprint_sweep_estate, open_sweep_estate, raws,
    set_drawer_bitmaps, DAY, FIRST_SWEEP, SWEEP_BODY, SWEEP_NOW, VAGUE,
};

/// Which path the second sweep takes to resolve the vague target.
#[derive(Clone, Copy, Debug)]
enum TargetPath {
    /// The aged target is pooled and resolved through `fold_target_by_id` in
    /// `consolidation_sweep_report`. The map holds active, accepted, and contested
    /// fold targets (R-150).
    Pool,
    /// The target is inside the 90-day age gate, so it is resolved off-pool
    /// through `get_drawers` in `consolidation_sweep_report`.
    OffPool,
}

impl TargetPath {
    /// The second sweep's clock. A pooled target is more than 90 days old at it. An
    /// off-pool target is 10 days old, which is inside the 90-day gate.
    fn second_sweep_at(self) -> i64 {
        match self {
            TargetPath::Pool => FIRST_SWEEP + 91 * DAY,
            TargetPath::OffPool => FIRST_SWEEP + 10 * DAY,
        }
    }
}

/// Returns the fold-in count of a second sweep whose vague target has state raw
/// `raw`. The count is 1 exactly when the target is an admitted fold target.
///
/// The first sweep makes a real vague item from three identical Cluster A drawers
/// (the D5 minimum), so the item carries `_consolidated_from` constituents. The
/// second sweep folds one new Cluster A candidate into it. A fold refuses unless
/// the enlarged constituent set has at least three members
/// (`fold_in_transactionally` in drawer_store_inmemory.rs), and the three existing constituents provide
/// that. The state gate under test sits before the fold and is the only thing
/// that varies between raws.
///
/// The config pins `hamming_ceiling: Some(0)`. The bodies are identical, so the
/// distance is 0, and the derived ceiling is not needed.
fn sweep_fold_ins(raw: i64, path: TargetPath) -> (usize, usize) {
    sweep_fold_ins_check(raw, path, false)
}

struct FoldFixture {
    coord: EstateCoordinator,
    handle: EstateHandle,
    storage: Arc<dyn Storage>,
    target: Drawer,
    candidate: String,
    config: ConsolidationConfig,
}

/// Builds a real vague target with the D5 minimum of three constituents and
/// one unrepresented candidate. Distance-only state sweeps can reuse it without folds.
fn fold_fixture(path: TargetPath) -> FoldFixture {
    let (coord, handle, storage) = open_sweep_estate();
    let config = ConsolidationConfig {
        hamming_ceiling: Some(0),
        ..ConsolidationConfig::default()
    };

    // Three identical drawers: the D5 minimum cluster size.
    for _ in 0..3 {
        capture_sweep_drawer(&coord, &handle, &storage, SWEEP_BODY, SWEEP_NOW, 0, 0);
    }
    fingerprint_sweep_estate(&coord, &handle, FIRST_SWEEP - DAY);
    let made = coord
        .consolidation_sweep_report(&handle, FIRST_SWEEP, &config, None)
        .expect("vague item sweep");
    assert_eq!(
        made.new_vague_items, 1,
        "fixture: three identical drawers must make exactly one vague item"
    );

    let estate = coord.estate_for(&handle).expect("estate");
    let target = estate
        .all_drawers()
        .expect("all_drawers")
        .into_iter()
        .find(|d| (d.operational_bitmap & VAGUE) != 0)
        .expect("vague item");
    let at = path.second_sweep_at();
    let young = target.filed_at > at - config.minimum_age_seconds * 1000;
    assert_eq!(
        young,
        matches!(path, TargetPath::OffPool),
        "fixture: the vague target must take the {path:?} path at sweep time {at}"
    );
    let candidate = capture_sweep_drawer(&coord, &handle, &storage, SWEEP_BODY, SWEEP_NOW, 0, 0);
    fingerprint_sweep_estate(&coord, &handle, at - DAY);
    FoldFixture { coord, handle, storage, target, candidate, config }
}

fn sweep_fold_ins_check(raw: i64, path: TargetPath, fold_ready: bool) -> (usize, usize) {
    let FoldFixture { coord, handle, storage, target, config, .. } = fold_fixture(path);
    let at = path.second_sweep_at();
    let estate = coord.estate_for(&handle).expect("estate");
    set_drawer_bitmaps(&storage, &target.id, raw, target.operational_bitmap);
    // Pin the target lane to the new candidate: the pending regressions must
    // reach a real fold, not merely a distance rejection.
    if fold_ready {
        assert!(coord.write_structural_fingerprint(&handle, &target.id, SWEEP_BODY, at - DAY).expect("fold-ready target fingerprint"));
    }
    let before = estate.all_drawers().expect("before").into_iter().find(|d| d.id == target.id).unwrap();
    let result = coord.consolidation_sweep_report(&handle, at, &config, None);
    assert!(result.is_ok(), "fold sweep must complete ({path:?}, raw {raw}): {result:?}");
    let report = result.unwrap();
    if fold_ready && raw == 1 {
        let after = estate.all_drawers().expect("after").into_iter().find(|d| d.id == target.id).unwrap();
        assert_eq!(after, before, "pending target must be unchanged ({path:?})");
    }
    (report.fold_ins, report.fold_in_rejections)
}

/// Sweeps the target gate on one real consolidated fixture. A distance rejection
/// is counted only for an admitted target. Distinct fixed lane fingerprints keep
/// every attempt outside ceiling zero, so no fold changes the next raw's fixture.
fn admitted_targets(path: TargetPath) -> BTreeSet<i64> {
    use genius_locus_kit::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID;
    use substrate_types::Fingerprint256;

    let FoldFixture { coord, handle, storage, target, candidate, config } = fold_fixture(path);
    let vectors = coord.vector_store_for(&handle).expect("vector store");
    for (id, fingerprint) in [(&candidate, Fingerprint256::new(1, 0, 0, 0)),
                               (&target.id, Fingerprint256::new(3, 0, 0, 0))] {
        vectors.add_vector(id, &fingerprint, DISTILLATION_LANE_MODEL_ID, "1", FIRST_SWEEP).expect("target-gate vector");
    }
    let mut admitted = BTreeSet::new();
    for raw in raws() {
        set_drawer_bitmaps(&storage, &target.id, raw, target.operational_bitmap);
        let result = coord.consolidation_sweep_report(&handle, path.second_sweep_at(), &config, None);
        assert!(result.is_ok(), "fold sweep must complete ({path:?}, raw {raw}): {result:?}");
        let report = result.unwrap();
        assert_eq!(report.fold_ins, 0, "raw {raw}, {path:?}: distance one must exceed ceiling zero");
        if report.fold_ins + report.fold_in_rejections == 1 {
            admitted.insert(raw);
        }
    }
    admitted
}

/// Control: a Cluster A vague target (raw 0) takes the fold on both paths.
/// Proves the fixture reaches the fold, so a zero count for another raw is a
/// real refusal and not a dark lane.
#[test]
fn g2_control_cluster_a_target_folds_candidate_on_both_paths() {
    for path in [TargetPath::Pool, TargetPath::OffPool] {
        let (fold_ins, fold_in_rejections) = sweep_fold_ins(0, path);
        assert_eq!(
            fold_ins + fold_in_rejections,
            1,
            "control ({path:?}): a Cluster A vague target must be considered as a fold \
             target; got fold_ins={fold_ins} fold_in_rejections={fold_in_rejections}"
        );
    }
}

/// Pool path: an aged vague target is admitted as a fold target exactly for
/// {0,2,3}; pending is not a fold destination (R-150).
#[test]
fn g2_pool_vague_target_admits_exactly_active_accepted_contested() {
    let admitted = admitted_targets(TargetPath::Pool);
    assert_live_set("G2 consolidation sweep (pool vague target)", &admitted, &BTreeSet::from([0, 2, 3]));
}

/// Off-pool path: a young vague target, resolved through `get_drawers`, is
/// admitted as a fold target exactly for {0,2,3} (R-150).
#[test]
fn g2_off_pool_vague_target_admits_exactly_active_accepted_contested() {
    let admitted = admitted_targets(TargetPath::OffPool);
    assert_live_set("G2 consolidation sweep (off-pool vague target)", &admitted, &BTreeSet::from([0, 2, 3]));
}


#[test]
fn g2_pending_pool_target_is_unchanged_and_sweep_completes() {
    let (fold_ins, fold_in_rejections) = sweep_fold_ins_check(1, TargetPath::Pool, true);
    assert_eq!(fold_ins + fold_in_rejections, 0, "pending must never be a fold target");
}

#[test]
fn g2_pending_off_pool_target_is_unchanged_and_sweep_completes() {
    let (fold_ins, fold_in_rejections) = sweep_fold_ins_check(1, TargetPath::OffPool, true);
    assert_eq!(fold_ins + fold_in_rejections, 0, "pending must never be a fold target");
}

#[test]
fn g2_control_fold_ready_active_target_completes_one_fold_on_both_paths() {
    for path in [TargetPath::Pool, TargetPath::OffPool] {
        assert_eq!(sweep_fold_ins_check(0, path, true).0, 1, "fold-ready control ({path:?})");
    }
}
