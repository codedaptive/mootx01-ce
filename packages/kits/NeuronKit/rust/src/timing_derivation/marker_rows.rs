// timing_derivation/marker_rows.rs
//
// The `marker_rows` function.

/// Parses `rows=<n>` out of a marker reason ("session=<id> rows=<n>").
pub(super) fn marker_rows(reason: Option<&str>) -> Option<usize> {
    reason?
        .split(' ')
        .find_map(|tok| tok.strip_prefix("rows=").and_then(|n| n.parse().ok()))
}
