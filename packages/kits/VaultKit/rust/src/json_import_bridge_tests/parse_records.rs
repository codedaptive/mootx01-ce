// codechi:test zut
//! Seed-file parse: per-record validation errors.
//! Over 150 lines: one short test per record rule, all calling expect_error; some tests pack several cases.

use super::support::*;

#[test]
fn record_missing_id_names_the_index() {
    expect_error(
        &seed(
            r#"[{"content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "id", "missing or empty"],
    );
}

#[test]
fn duplicate_record_id_names_the_id() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "a", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                    {"id": "r2", "content": "b", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                    {"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[2]", "\"r1\"", "duplicate id"],
    );
}

#[test]
fn empty_content_names_the_record() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "\"r1\"", "content", "empty"],
    );
}

#[test]
fn missing_event_time_names_the_record() {
    expect_error(
        &seed(r#"[{"id": "r1", "content": "c", "room": "rm"}]"#, "[]", "[]"),
        &["record[0]", "\"r1\"", "event_time", "missing"],
    );
}

#[test]
fn bad_event_time_names_the_value() {
    // Garbage.
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "yesterday", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "event_time", "yesterday"],
    );
    // Offset form is rejected — schema v1 pins UTC "Z" (cross-port parity).
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00+02:00", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "event_time", "+02:00"],
    );
    // Fraction width other than 3 digits is rejected (pinned shape).
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00.25Z", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "event_time", "0.25Z"],
    );
    // Calendar-invalid date is rejected.
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-02-30T00:00:00Z", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "event_time", "2026-02-30"],
    );
}

// Non-ASCII digits are rejected (is_ascii_digit); this test locks that
// invariant against future drift.
#[test]
fn event_time_non_ascii_digit_is_hard_error() {
    // Arabic-Indic digit U+0661 '١' in the year position. Rust's is_ascii_digit()
    // correctly rejects non-ASCII digits.
    // "٢026" — Arabic-Indic 2 (U+0662) as the first year digit.
    let arabic_year = "\u{0662}026-01-01T00:00:00Z";
    expect_error(
        &seed(
            &format!("[{{\"id\": \"r1\", \"content\": \"c\", \"event_time\": \"{arabic_year}\", \"room\": \"rm\"}}]"),
            "[]",
            "[]",
        ),
        &["record[0]", "event_time"],
    );
}

#[test]
fn missing_room_names_the_record() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "\"r1\"", "room", "missing or empty"],
    );
}

#[test]
fn empty_wing_is_hard_error() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "wing": ""}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "wing", "empty"],
    );
}

#[test]
fn bad_enum_labels_are_hard_errors() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "kind": "poem"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "kind", "poem"],
    );
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "sensitivity": "hush"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "sensitivity", "hush"],
    );
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "exportability": "shared"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "exportability", "shared"],
    );
}

#[test]
fn secret_public_rejected_in_total_validation() {
    // The storage gate refuses secret+public on every write; the
    // validator must reject it BEFORE any window commits, or a
    // multi-window seed could land partially (I-22).
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "sensitivity": "secret", "exportability": "public"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "\"r1\"", "public", "secret", "I-22"],
    );
    // secret + private (default) remains valid.
    parse_str(&seed(
        r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "sensitivity": "secret"}]"#,
        "[]",
        "[]",
    ))
    .expect("secret with default private exportability is valid");
}

#[test]
fn unknown_record_key_rejected() {
    expect_error(
        &seed(
            r#"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "mood": "hopeful"}]"#,
            "[]",
            "[]",
        ),
        &["record[0]", "unknown key", "mood"],
    );
}
