// codechi:test zut
use super::content_length;

#[test]
fn content_length_accepts_only_ascii_digits_within_i64() {
    let cases = [
        ("0", Some(0)),
        ("5", Some(5)),
        ("005", Some(5)),
        ("9223372036854775807", Some(9223372036854775807)),
        ("9223372036854775808", None),
        ("-5", None),
        ("+5", None),
        ("", None),
        ("1 2", None),
        ("abc", None),
        ("\u{a0}5", None),
        ("5\u{3000}", None),
        ("\u{0665}", None),
    ];
    let mut failures = Vec::new();
    for (value, expected) in cases {
        if std::panic::catch_unwind(|| {
            assert_eq!(content_length(value), expected, "{value:?}");
        }).is_err() {
            failures.push(value);
        }
    }
    assert!(failures.is_empty(), "Content-Length parse cases failed: {failures:?}");
}
