// dreaming_cycle/pair_last_seen/keys_to_prune.rs
//
// Picks the pair keys REM-BETA drops for age.

use std::collections::{BTreeMap, BTreeSet};

/// The keys of `consolidated` or `co_recall_counts` to drop for age: those
/// last co-recalled more than `window` seconds before `now` (strictly), unless
/// the pair's confidence is at least `min_confidence` and its count at least
/// `min_attempts`. A key missing from one map fails that map's condition. A
/// key with no time in `last_seen` is never returned.
pub(crate) fn keys_to_prune(
    consolidated: &BTreeMap<String, f32>,
    co_recall_counts: &BTreeMap<String, u64>,
    last_seen: &BTreeMap<String, f64>,
    now: f64,
    window: f64,
    min_confidence: f32,
    min_attempts: i64,
) -> BTreeSet<String> {
    let is_confident = |key: &String| {
        let confident = consolidated.get(key).is_some_and(|c| *c >= min_confidence);
        // A negative `min_attempts` has no u64 form and every count meets it.
        let attempted = co_recall_counts.get(key).is_some_and(|count| {
            u64::try_from(min_attempts).map_or(true, |minimum| *count >= minimum)
        });
        confident && attempted
    };
    consolidated
        .keys()
        .chain(co_recall_counts.keys())
        .filter(|key| last_seen.get(*key).is_some_and(|last| now - last > window))
        .filter(|key| !is_confident(key))
        .cloned()
        .collect()
}
