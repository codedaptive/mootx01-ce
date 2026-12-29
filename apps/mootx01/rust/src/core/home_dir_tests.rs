// codechi:test zut
use super::home_from;
use std::path::PathBuf;

#[test]
fn home_from_cases() {
    let cases = [
        ("set", Some("/Users/x"), PathBuf::from("/Users/x")),
        ("set windows profile", Some(r"C:\Users\x"), PathBuf::from(r"C:\Users\x")),
        ("unset", None, PathBuf::from(".")),
    ];
    for (name, value, expected) in cases {
        assert_eq!(home_from(value.map(str::to_string)), expected, "{name}");
    }
}
