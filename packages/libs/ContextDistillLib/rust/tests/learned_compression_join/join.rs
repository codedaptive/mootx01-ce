// codechi:test zit
//! Every join case matches the vector file.

use super::check_case::check_case;
use super::parse_suite::parse_suite;
use super::support::{load_vector_file, VECTOR_PATH};

#[test]
fn compression_join_matches_vector() {
    let file = load_vector_file();
    let suite = parse_suite(&file);
    assert!(!suite.cases.is_empty(), "vector file has no cases; the test would pass vacuously");

    let failing: Vec<Vec<String>> = suite
        .cases
        .iter()
        .map(|case| check_case(&suite, case))
        .filter(|mismatches| !mismatches.is_empty())
        .collect();
    let lines: Vec<String> = failing.iter().flatten().cloned().collect();
    assert!(
        failing.is_empty(),
        "{} of {} learned-compression join cases failed in {VECTOR_PATH}:\n{}",
        failing.len(),
        suite.cases.len(),
        lines.join("\n"),
    );
}
