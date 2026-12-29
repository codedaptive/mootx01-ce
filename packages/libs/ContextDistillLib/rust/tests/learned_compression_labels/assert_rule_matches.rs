//! Runs every case of one rule and fails once with every mismatch.

use super::check_case::check_case;
use super::parse_suite::parse_suite;
use super::support::{load_vector_file, Case, VECTOR_PATH};

/// Runs every case of one rule and fails with every mismatch, so one run lists every case
/// that disagrees with the vector file.
pub(super) fn assert_rule_matches(rule: &str) {
    let suite = parse_suite(&load_vector_file());
    let cases: Vec<&Case> = suite.cases.iter().filter(|case| case.rule == rule).collect();
    assert!(!cases.is_empty(), "vector file has no `{rule}` cases; the test would pass vacuously");
    let failing: Vec<Vec<String>> = cases
        .iter()
        .map(|case| check_case(&suite, case))
        .filter(|mismatches| !mismatches.is_empty())
        .collect();
    let lines: Vec<String> = failing.iter().flatten().cloned().collect();
    assert!(
        failing.is_empty(),
        "{} of {} `{rule}` cases failed in {VECTOR_PATH}:\n{}",
        failing.len(),
        cases.len(),
        lines.join("\n"),
    );
}
