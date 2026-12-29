// codechi:test zit
use loopback_http::ContentLength;

#[test]
fn parse() {
    let rows: [(&str, Option<&str>, ContentLength); 23] = [
        ("CL-1", Some("0"), ContentLength::Length(0)),
        ("CL-2", Some("5"), ContentLength::Length(5)),
        ("CL-3", Some("007"), ContentLength::Length(7)),
        ("CL-4", Some("010"), ContentLength::Length(10)),
        ("CL-5", Some("9223372036854775807"), ContentLength::Length(9_223_372_036_854_775_807)),
        ("CL-6", Some(""), ContentLength::Invalid),
        ("CL-7", Some("-1"), ContentLength::Invalid),
        ("CL-8", Some("+5"), ContentLength::Invalid),
        ("CL-9", Some("abc"), ContentLength::Invalid),
        ("CL-10", Some("5 5"), ContentLength::Invalid),
        ("CL-11", Some(" 5"), ContentLength::Length(5)),
        ("CL-12", Some("5\u{00A0}"), ContentLength::Invalid),
        ("CL-13", Some("\u{0665}"), ContentLength::Invalid),
        ("CL-14", Some("9223372036854775808"), ContentLength::Invalid),
        ("CL-15", Some("99999999999999999999"), ContentLength::Invalid),
        ("CL-16", Some("5\t"), ContentLength::Length(5)),
        ("CL-17", Some("\t 12 \t"), ContentLength::Length(12)),
        ("CL-18", Some("\u{00A0}5"), ContentLength::Invalid),
        ("CL-19", Some("\u{3000}5"), ContentLength::Invalid),
        ("CL-20", Some("5\u{3000}"), ContentLength::Invalid),
        ("CL-21", Some("   "), ContentLength::Invalid),
        ("CL-22", Some("5\n"), ContentLength::Invalid),
        ("CL-23", None, ContentLength::Absent),
    ];
    for (id, value, expected) in rows {
        assert_eq!(ContentLength::parse(value), expected, "{id}");
    }
}
