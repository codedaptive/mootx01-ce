// codechi:test rit
// Vague and similar recall at a `usize::MAX` limit return every hit.

use std::collections::BTreeSet;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::filter::Filter;

use super::support::{index_float_lane, provisioned, seed, NOW, QUERY, VAGUE};

#[test]
fn vague_recall_at_int_max_limit_returns_every_hit() {
    let (coord, handle, storage) = provisioned("vague-int-max");
    let id = seed(&coord, &handle, &storage, QUERY, 0, VAGUE);
    assert!(coord.write_structural_fingerprint(&handle, &id, QUERY, NOW).unwrap());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        coord.vague_recall(&handle, QUERY, usize::MAX, 0, 0).unwrap()
    }));
    let observed: Vec<String> = result
        .map(|r| r.vague_hits.into_iter().map(|d| d.id).collect()).unwrap_or_default();
    assert_eq!(observed, vec![id]);
}

#[test]
fn similar_recall_at_int_max_limit_returns_every_hit() {
    let (coord, handle, storage) = provisioned("similar-int-max");
    let id = seed(&coord, &handle, &storage, QUERY, 0, 0);
    index_float_lane(&coord, &handle, &id);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        coord.similar_recall(&handle, QUERY, usize::MAX,
            Filter::SensitivityAtMost(AdjectiveSensitivity::Secret), NOW).unwrap()
    }));
    let observed: Vec<String> = result
        .map(|hits| hits.into_iter().map(|hit| hit.id).collect()).unwrap_or_default();
    // Every hit is every drawer on the float lane: the seeded drawer and the
    // hint drawers provisioning indexed, all live at normal sensitivity. Each
    // comes back once, the seeded drawer (its text is the query) first.
    let lane: BTreeSet<String> = coord.corpus_for(&handle).expect("corpus")
        .indexed_source_ids().expect("indexed ids").into_iter().collect();
    assert!(lane.contains(&id), "the seeded drawer must be on the float lane");
    assert_eq!(observed.first(), Some(&id), "the seeded drawer must rank first");
    assert_eq!(observed.len(), lane.len(), "each lane drawer must surface exactly once");
    assert_eq!(observed.into_iter().collect::<BTreeSet<_>>(), lane);
}
