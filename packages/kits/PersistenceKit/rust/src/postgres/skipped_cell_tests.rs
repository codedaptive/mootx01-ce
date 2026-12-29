// codechi:test zut
use super::skipped_cell;

#[test]
fn skipped_cell_classification_cases() {
    let cases: [(&str, bool); 5] = [
        ("postgres read failed: timestamp infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z", true),
        ("postgres read failed: timestamp -infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z", true),
        (
            "postgres read failed: timestamp 300000000000000000 microseconds since 2000-01-01T00:00:00Z is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z",
            true,
        ),
        ("postgres read failed: column type mismatch", false),
        (
            "postgres read failed: timestamp 5 microseconds since 2000-01-01T00:00:00Z is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z",
            false,
        ),
    ];

    for (stored_text, out_of_range) in cases {
        let expected = if out_of_range { ("timestamp is outside 0001-9999", Some(stored_text)) } else { (stored_text, None) };
        assert_eq!(skipped_cell(stored_text), expected, "{stored_text}");
    }
}
