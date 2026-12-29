// pair_last_seen.rs
//
// The pure rules behind REM-BETA's age prune (S-623 item 2). The daemon keeps,
// per pair key, the epoch seconds of the pair's last co-recall. A pair that
// has not been co-recalled for longer than the prune window is dropped unless
// it is confident on both counts, so `consolidated` and `co_recall_counts`
// stay bounded by recent recall activity. Twin of Swift `DreamingPairLastSeen`.

mod keys_to_prune;
mod stamp_unseen_pairs;

pub(super) use keys_to_prune::keys_to_prune;
pub(super) use stamp_unseen_pairs::stamp_unseen_pairs;

#[cfg(test)]
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests {
    use super::*;

    fn times(entries: &[(&str, f64)]) -> BTreeMap<String, f64> {
        entries.iter().map(|(k, v)| ((*k).to_string(), *v)).collect()
    }

    fn confidences(entries: &[(&str, f32)]) -> BTreeMap<String, f32> {
        entries.iter().map(|(k, v)| ((*k).to_string(), *v)).collect()
    }

    fn counts(entries: &[(&str, u64)]) -> BTreeMap<String, u64> {
        entries.iter().map(|(k, v)| ((*k).to_string(), *v)).collect()
    }

    fn set(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|key| (*key).to_string()).collect()
    }

    #[test]
    fn stamping_unseen_stamps_missing_and_keeps_existing() {
        let mut last_seen = times(&[("a|b", 100.0), ("g|h", 200.0)]);
        stamp_unseen_pairs(
            &mut last_seen,
            &confidences(&[("a|b", 0.9), ("c|d", 0.2)]),
            &counts(&[("c|d", 1), ("e|f", 4)]),
            300.0,
        );
        assert_eq!(
            last_seen,
            times(&[("a|b", 100.0), ("c|d", 300.0), ("e|f", 300.0), ("g|h", 200.0)])
        );
    }

    #[test]
    fn keys_to_prune_uses_strict_window_boundary() {
        let result = keys_to_prune(
            &confidences(&[("a|b", 0.3), ("c|d", 0.3), ("e|f", 0.3)]),
            &counts(&[("a|b", 1), ("c|d", 1), ("e|f", 1)]),
            &times(&[("a|b", 89.0), ("c|d", 90.0), ("e|f", 91.0)]),
            100.0,
            10.0,
            0.7,
            3,
        );
        assert_eq!(result, set(&["a|b"]));
    }

    #[test]
    fn keys_to_prune_requires_both_confidence_conditions() {
        let result = keys_to_prune(
            &confidences(&[("a|b", 0.7), ("c|d", 0.9), ("e|f", 0.6), ("g|h", 0.6)]),
            &counts(&[("a|b", 3), ("c|d", 2), ("e|f", 3), ("g|h", 2)]),
            &times(&[("a|b", 80.0), ("c|d", 80.0), ("e|f", 80.0), ("g|h", 80.0)]),
            100.0,
            10.0,
            0.7,
            3,
        );
        assert_eq!(result, set(&["c|d", "e|f", "g|h"]));
    }

    #[test]
    fn keys_to_prune_includes_keys_in_only_one_map() {
        let result = keys_to_prune(
            &confidences(&[("a|b", 0.9)]),
            &counts(&[("c|d", 4)]),
            &times(&[("a|b", 80.0), ("c|d", 80.0), ("e|f", 80.0)]),
            100.0,
            10.0,
            0.7,
            3,
        );
        assert_eq!(result, set(&["a|b", "c|d"]));
    }

    #[test]
    fn keys_to_prune_treats_nan_confidence_as_unconfident() {
        let result = keys_to_prune(
            &confidences(&[("a|b", f32::NAN)]),
            &counts(&[("a|b", 3)]),
            &times(&[("a|b", 80.0)]),
            100.0,
            10.0,
            0.7,
            3,
        );
        assert_eq!(result, set(&["a|b"]));
    }
}
