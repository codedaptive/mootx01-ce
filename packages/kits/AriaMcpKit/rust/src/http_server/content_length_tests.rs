// codechi:test zut
use super::content_length::content_length;

#[test]
fn content_length_matches_swift_rule() {
    let cases: [(&str, &[(&str, &str)], Option<usize>); 18] = [
        (
            "differing Content-Length",
            &[("Content-Length", " 999"), ("content-length", " 40")],
            None,
        ),
        (
            "differing Content-Length in another case",
            &[("Content-Length", "999"), ("cOnTeNt-LeNgTh", "40")],
            None,
        ),
        (
            "fullwidth digit Content-Length",
            &[("Content-Length", "\u{FF14}\u{FF10}")],
            None,
        ),
        (
            "Arabic-Indic digit Content-Length",
            &[("Content-Length", "\u{0664}\u{0660}")],
            None,
        ),
        (
            "ideographic space Content-Length",
            &[("Content-Length", "\u{3000}40")],
            None,
        ),
        ("signed Content-Length", &[("Content-Length", " +40")], None),
        ("negative Content-Length", &[("Content-Length", " -5")], None),
        ("non-digit Content-Length", &[("Content-Length", " abc")], None),
        ("empty Content-Length", &[("Content-Length", " ")], None),
        ("inner space Content-Length", &[("Content-Length", " 4 0")], None),
        ("list Content-Length", &[("Content-Length", " 40, 40")], None),
        (
            "nonbreaking space Content-Length",
            &[("Content-Length", " \u{00a0}40")],
            None,
        ),
        (
            "overflowing Content-Length",
            &[("Content-Length", " 99999999999999999999")],
            None,
        ),
        (
            "equal Content-Length repeated",
            &[("Content-Length", " 40"), ("content-length", " 040")],
            Some(40),
        ),
        (
            "Content-Length padded with SP and HTAB",
            &[("Content-Length", " \t4\t ")],
            Some(4),
        ),
        ("zero Content-Length", &[("Content-Length", " 0")], Some(0)),
        ("absent Content-Length", &[("Host", " localhost")], Some(0)),
        ("Content-Length name case", &[("CONTENT-LENGTH", " 7")], Some(7)),
    ];

    let mut mismatches = Vec::new();
    for (name, fields, expected) in cases {
        let actual = content_length(fields);
        if actual != expected {
            mismatches.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
