// codechi:test zut
//! Unit tests for `parse_content_length`, twin to LoopbackHTTP's ContentLengthTests
//! CL-1 to CL-22. CL-23 (the header absent) is `read_request`'s case, covered by the
//! integration test `absent_or_agreeing_content_length_runs_the_verb`.

use super::parse_content_length;

#[test]
fn parse_content_length_matches_loopbackhttp_vectors() {
    let rows: [(&str, &str, Option<usize>); 22] = [
        ("CL-1", "0", Some(0)),
        ("CL-2", "5", Some(5)),
        ("CL-3", "007", Some(7)),
        ("CL-4", "010", Some(10)),
        ("CL-5", "9223372036854775807", Some(9223372036854775807)),
        ("CL-6", "", None),
        ("CL-7", "-1", None),
        ("CL-8", "+5", None),
        ("CL-9", "abc", None),
        ("CL-10", "5 5", None),
        ("CL-11", " 5", Some(5)),
        ("CL-12", "5\u{a0}", None),
        ("CL-13", "\u{665}", None),
        ("CL-14", "9223372036854775808", None),
        ("CL-15", "99999999999999999999", None),
        ("CL-16", "5\t", Some(5)),
        ("CL-17", "\t 12 \t", Some(12)),
        ("CL-18", "\u{a0}5", None),
        ("CL-19", "\u{3000}5", None),
        ("CL-20", "5\u{3000}", None),
        ("CL-21", "   ", None),
        ("CL-22", "5\n", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(_, value, want)| parse_content_length(value) != *want)
        .map(|(id, value, want)| format!("{id} {value:?}: want {want:?}"))
        .collect();
    assert!(failures.is_empty(), "parse_content_length rows: {}", failures.join("; "));
}
