// codechi:test rit
// MARK: - G3: similar recall

use std::collections::BTreeSet;

use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::filter::Filter;

use super::support::{
    assert_live_set, cluster_a, index_float_lane, provisioned, raws, seed, set_drawer_bitmaps, NOW,
    QUERY,
};

/// Control: a normal drawer indexed on the float lane surfaces from
/// `similar_recall`. Proves the float lane reaches the reader under test.
#[test]
fn g3_control_normal_drawer_surfaces_from_float_lane() {
    let (coord, handle, storage) = provisioned("g3-control");
    let id = seed(&coord, &handle, &storage, QUERY, 0, 0);
    index_float_lane(&coord, &handle, &id);
    let hits = coord
        .similar_recall(&handle, QUERY, 64, Filter::SensitivityAtMost(AdjectiveSensitivity::Secret), NOW)
        .expect("similar recall");
    assert!(
        hits.iter().any(|h| h.id == id),
        "control: a normal drawer must surface from similar_recall; the float lane is dark"
    );
}

/// G3: an explicit all-state frame admits {0,1,2,3,17,18,19,32}.
/// Superseded, tombstoned and undeclared raws never surface.
///
/// A state-naming tautology suppresses the frame's implicit CurrentlyBelieve
/// filter, isolating the similar-recall site gate and its historical states.
#[test]
fn g3_similar_recall_surfaces_exactly_the_contract_set() {
    let (coord, handle, storage) = provisioned("g3-similar");
    let id = seed(&coord, &handle, &storage, QUERY, 0, 0);
    index_float_lane(&coord, &handle, &id);
    let mut observed = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &id, r, 0);
        let hits = coord
            .similar_recall(&handle, QUERY, 64, Filter::Any(vec![
                Filter::State(State::Rejected),
                Filter::Not(Box::new(Filter::State(State::Rejected))),
            ]), NOW)
            .unwrap_or_else(|error| panic!("raw {r}: similar recall failed: {error:?}"));
        if hits.iter().any(|h| h.id == id) {
            observed.insert(r);
        }
    }
    assert_live_set("G3 similar recall", &observed, &BTreeSet::from([0, 1, 2, 3, 17, 18, 19, 32]));
}

/// Recall limit for the G3 default-frame sweep. The float lane holds one drawer
/// whose state is restamped per raw; 256 is a margin, not a lane size.
const G3_POOL_LIMIT: usize = 256;

/// G3, default frame: a caller that names no state filter gets the evaluator's
/// `CurrentlyBelieve` default, so only Cluster A surfaces.
#[test]
fn g3_similar_recall_default_frame_surfaces_exactly_cluster_a() {
    let (coord, handle, storage) = provisioned("g3-default");
    let id = seed(&coord, &handle, &storage, QUERY, 0, 0);
    index_float_lane(&coord, &handle, &id);
    let mut observed = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &id, r, 0);
        let hits = coord
            .similar_recall(&handle, QUERY, G3_POOL_LIMIT, Filter::SensitivityAtMost(AdjectiveSensitivity::Secret), NOW)
            .unwrap_or_else(|error| panic!("raw {r}: similar recall failed: {error:?}"));
        if hits.iter().any(|h| h.id == id) {
            observed.insert(r);
        }
    }
    assert_live_set("G3 similar recall (default frame)", &observed, &cluster_a());
}


#[test]
fn g3_similar_recall_rejected_frame_returns_only_declared_raw32() {
    let (coord, handle, storage) = provisioned("g3-rejected");
    let id = seed(&coord, &handle, &storage, QUERY, 0, 0);
    index_float_lane(&coord, &handle, &id);
    let mut observed = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &id, r, 0);
        let hits = coord.similar_recall(&handle, QUERY, 64, Filter::State(State::Rejected), NOW).unwrap_or_else(|error| panic!("raw {r}: similar recall failed: {error:?}"));
        if hits.iter().any(|h| h.id == id) { observed.insert(r); }
    }
    assert_live_set("G3 rejected frame", &observed, &BTreeSet::from([32]));
}
