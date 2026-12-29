// dreaming_cycle/pair_last_seen/stamp_unseen_pairs.rs
//
// Stamps pairs that have no last co-recall time yet with the current time.

use std::collections::BTreeMap;

/// Gives every key of `consolidated` or `co_recall_counts` that has no time in
/// `last_seen` the time `now`; a key that already has a time keeps it. ALPHA,
/// THETA and BETA call it as they start, so a pair restored from state saved
/// before times were kept expires one full window after the first cycle that
/// sees it.
pub(crate) fn stamp_unseen_pairs(
    last_seen: &mut BTreeMap<String, f64>,
    consolidated: &BTreeMap<String, f32>,
    co_recall_counts: &BTreeMap<String, u64>,
    now: f64,
) {
    for key in consolidated.keys().chain(co_recall_counts.keys()) {
        last_seen.entry(key.clone()).or_insert(now);
    }
}
