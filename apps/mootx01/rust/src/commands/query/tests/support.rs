//! commands/query/tests/support.rs — shared helper for the query tests: an argv literal as owned
//! strings.

/// Turns an argv literal into the owned strings `parse_kv_args` takes.
pub(super) fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}
