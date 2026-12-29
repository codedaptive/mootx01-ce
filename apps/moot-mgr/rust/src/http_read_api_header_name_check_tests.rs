// codechi:test zut
//! Unit tests for `is_token`, the RFC 9110 header-name check.

use super::is_token;

#[test]
fn is_token_accepts_tchar_names_only() {
    let rows: [(&str, bool); 16] = [
        ("Host", true),
        ("x-probe", true),
        ("X-!#$%&'*+.^_`|~9", true),
        ("a", true),
        ("", false),
        ("Host\u{a0}", false),
        ("x probe", false),
        ("x(probe)", false),
        ("x@probe", false),
        ("x/probe", false),
        ("x\"probe", false),
        ("x:probe", false),
        ("x\u{3000}", false),
        ("\u{212a}", false),
        ("é", false),
        ("x\u{0301}", false),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(name, want)| is_token(name) != *want)
        .map(|(name, want)| format!("{name:?}: want {want}"))
        .collect();
    assert!(failures.is_empty(), "is_token rows: {}", failures.join("; "));
}
