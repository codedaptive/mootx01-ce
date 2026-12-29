use super::*;

/// Whether an adjective write from `prior` to `after` is a re-grade: any
/// access field (bits 6-23) differs.
pub fn triggers(prior: i64, after: i64) -> bool {
    (prior ^ after) & ACCESS_MASK != 0
}
