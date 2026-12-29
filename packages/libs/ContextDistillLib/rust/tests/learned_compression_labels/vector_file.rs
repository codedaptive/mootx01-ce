// codechi:test zit
//! The label vector file loads with one parsed case per entry, each with a rule these
//! tests read.

use super::parse_suite::parse_suite;
use super::support::{
    field, load_vector_file, text_field, SCORE_TIE_RULE, SPAN_LAYOUT, SPEAKER_LABEL_RULE,
};

use std::collections::HashSet;

#[test]
fn label_vector_file_loads_with_one_entry_per_case() {
    let file = load_vector_file();
    assert_eq!(
        text_field(&file, "spanLayout"),
        SPAN_LAYOUT,
        "vector file: spanLayout does not match the layout this test reads",
    );
    assert_eq!(text_field(field(&file, "request"), "strategy"), "learnedRequired");
    let suite = parse_suite(&file);
    assert!(!suite.cases.is_empty(), "vector file has no cases; the test would pass vacuously");
    assert!(
        suite.cases.iter().any(|case| case.rule == SPEAKER_LABEL_RULE),
        "vector file has no `{SPEAKER_LABEL_RULE}` cases",
    );
    assert!(
        suite.cases.iter().any(|case| case.rule == SCORE_TIE_RULE),
        "vector file has no `{SCORE_TIE_RULE}` cases",
    );
    for case in &suite.cases {
        assert!(
            case.rule == SPEAKER_LABEL_RULE || case.rule == SCORE_TIE_RULE,
            "case `{}` has rule `{}`, which this test does not read",
            case.name,
            case.rule,
        );
    }
    let names: HashSet<&str> = suite.cases.iter().map(|case| case.name.as_str()).collect();
    assert_eq!(names.len(), suite.cases.len(), "vector file: case names are not unique");
}
