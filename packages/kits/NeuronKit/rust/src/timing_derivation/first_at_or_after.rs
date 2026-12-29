// timing_derivation/first_at_or_after.rs
//
// The `first_at_or_after` function.

/// First element >= t in an ascending-sorted slice (binary search).
pub(super) fn first_at_or_after(t: i64, sorted: &[i64]) -> Option<i64> {
    let idx = sorted.partition_point(|&x| x < t);
    sorted.get(idx).copied()
}
