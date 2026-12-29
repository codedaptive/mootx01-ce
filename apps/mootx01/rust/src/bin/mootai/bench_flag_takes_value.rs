//! `bench_flag_takes_value`: whether a bench flag takes a value.

/// The parser and stress rewrite share this rule: only stress and hold omit a
/// value; the forwarding delimiter is handled separately.
pub(super) fn bench_flag_takes_value(flag: &str) -> bool { !matches!(flag, "--stress" | "--hold") }
