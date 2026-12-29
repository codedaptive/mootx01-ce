use crate::resident_output_object_refusal::resident_output_object_refusal;

#[test]
fn resident_output_object_refusal_cases() {
    let cases = [
        ("{\"a\":1}", None),
        ("[1]", Some("output is not a JSON object: 3 scalars, top-level array")),
        ("\"e\u{301}\"", Some("output is not a JSON object: 4 scalars, top-level string")),
        ("12", Some("output is not a JSON object: 2 scalars, top-level number")),
        ("true", Some("output is not a JSON object: 4 scalars, top-level boolean")),
        ("null", Some("output is not a JSON object: 4 scalars, top-level null")),
        ("{\"a\":", Some("output is not a JSON object: 5 scalars, invalid JSON at line 1 column 5")),
        ("", Some("output is not a JSON object: 0 scalars, invalid JSON at line 1 column 0")),
    ];
    let mut failures = Vec::new();
    for (index, (input, expected)) in cases.into_iter().enumerate() {
        let actual = resident_output_object_refusal(input);
        if actual.as_deref() != expected {
            failures.push((index, actual, expected));
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
