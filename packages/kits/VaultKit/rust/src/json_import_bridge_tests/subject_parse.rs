// codechi:test zut
//! Schema v1.1 subject field: parse and validation.
//! Over 150 lines: one short test per subject rule, all on the parse helpers, plus one constant check.

use super::support::*;

// MARK: Part 4 — schema v1.1 subject field

#[test]
fn subject_valid_parsed() {
    let file = parse_str(&seed(
        r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm", "subject": "First sentence of content."}]"#,
        "[]",
        "[]",
    ))
    .expect("valid");
    assert_eq!(file.records[0].subject.as_deref(), Some("First sentence of content."));
}

#[test]
fn subject_absent_is_none() {
    let file = parse_str(&seed(ONE_RECORD, "[]", "[]")).expect("valid");
    assert!(
        file.records[0].subject.is_none(),
        "absent subject must be None"
    );
}

#[test]
fn subject_at_limit_is_valid() {
    // Exactly 120 characters — at the contract limit, must succeed.
    let at_limit: String = "A".repeat(120);
    let file = parse_str(&seed(
        &format!(
            r#"[{{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "subject": "{at_limit}"}}]"#
        ),
        "[]",
        "[]",
    ))
    .expect("valid");
    assert_eq!(file.records[0].subject.as_ref().map(|s| s.len()), Some(120));
}

#[test]
fn subject_too_long_is_hard_error() {
    // 121 characters — exceeds the 120-char contract.
    let over: String = "B".repeat(121);
    expect_error(
        &seed(
            &format!(
                r#"[{{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
                       "room": "rm", "subject": "{over}"}}]"#
            ),
            "[]",
            "[]",
        ),
        &["subject", "120"],
    );
}

#[test]
fn subject_empty_is_hard_error() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "subject": ""}]"#,
            "[]",
            "[]",
        ),
        &["subject", "empty"],
    );
}

// SubjectRegister trimmed-single-line rule regressions.

#[test]
fn subject_multiline_is_hard_error() {
    // A crafted multiline subject would render verbatim in MCP recall output
    // as trusted compact text — the violations() gate rejects it at parse time
    // before any window commit.
    expect_error(
        &seed(
            "[{\"id\": \"r1\", \"content\": \"c1\", \"event_time\": \"2026-01-01T00:00:00Z\", \
               \"room\": \"rm\", \"subject\": \"Line one\\nLine two\"}]",
            "[]",
            "[]",
        ),
        &["subject", "single line"],
    );
}

#[test]
fn subject_untrimmed_is_hard_error() {
    // Leading whitespace is rejected via SubjectViolation::Untrimmed.
    // Trailing whitespace would equally be rejected — one case is enough
    // since both paths hit the same violations() arm.
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "subject": " leading space"}]"#,
            "[]",
            "[]",
        ),
        &["subject", "whitespace"],
    );
}

// A subject can break several rules at once; SubjectRegister reports them
// in a fixed order and the parse names only the first. " a\nb" is both
// untrimmed and multiline, and Untrimmed comes first.
#[test]
fn subject_first_violation_is_the_one_named() {
    let message = invalid_subject_message(&seed(
        r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm", "subject": " a\nb"}]"#,
        "[]",
        "[]",
    ));
    assert!(message.contains("whitespace"), "got: {message}");
    assert!(
        !message.contains("single line"),
        "the second violation must not be named; got: {message}"
    );
}

#[test]
fn subject_narrative_frame_is_hard_error() {
    // "Note: " is a narrative-frame prefix: a subject states the claim, it
    // does not introduce itself.
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "subject": "Note: deploy gate changed."}]"#,
            "[]",
            "[]",
        ),
        &["subject", "narrative-frame"],
    );
}

#[test]
fn subject_non_string_is_hard_error() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "subject": 5}]"#,
            "[]",
            "[]",
        ),
        &["subject is not a string"],
    );
}

#[test]
fn subject_pipeline_tier_constant_is_import_v1() {
    assert_eq!(locus_kit::drawer_store::SUBJECT_PIPELINE_IMPORT_V1, "import-v1");
}

#[test]
fn import_determinism_subject_same_parse_twice() {
    let json = seed(
        r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm", "subject": "Deterministic subject."},
              {"id": "r2", "content": "c2", "event_time": "2026-01-02T00:00:00Z",
               "room": "rm"}]"#,
        "[]",
        "[]",
    );
    let a = parse_str(&json).expect("parse a");
    let b = parse_str(&json).expect("parse b");
    assert_eq!(a.records[0].subject, b.records[0].subject);
    assert_eq!(a.records[1].subject, b.records[1].subject);
    assert!(a.records[0].subject.is_some());
    assert!(a.records[1].subject.is_none());
}
