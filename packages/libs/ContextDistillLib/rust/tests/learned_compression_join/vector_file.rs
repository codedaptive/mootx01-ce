// codechi:test zit
//! The vector file loads with one parsed case per entry.

use super::parse_suite::parse_suite;
use super::support::{field, load_vector_file, text_field, SPAN_LAYOUT};

/// Mirrors Swift `vectorFileLoadsWithOneEntryPerCase`: the header fields this test reads,
/// and one parsed case per JSON entry with unique names. An empty or unreadable case list
/// fails here, so the join test in join.rs cannot pass vacuously.
#[test]
fn vector_file_loads_with_one_entry_per_case() {
    let file = load_vector_file();
    assert_eq!(text_field(&file, "spanLayout"), SPAN_LAYOUT);
    assert_eq!(text_field(field(&file, "request"), "strategy"), "learnedRequired");
    let entries = field(&file, "cases")
        .as_array()
        .unwrap_or_else(|| panic!("vector file: cases is not an array"));
    assert!(!entries.is_empty(), "vector file has no cases");
    let suite = parse_suite(&file);
    assert_eq!(suite.cases.len(), entries.len(), "every JSON entry must parse to one case");
    let unique: std::collections::HashSet<&str> =
        suite.cases.iter().map(|case| case.name.as_str()).collect();
    assert_eq!(unique.len(), suite.cases.len(), "case names must be unique");
}
