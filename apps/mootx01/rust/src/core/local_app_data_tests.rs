// codechi:test zit
use super::local_app_data_from;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn local_app_data_from_cases() {
    let home = Path::new("home");
    let fallback = PathBuf::from("home").join("AppData").join("Local");
    let cases = [
        ("unset", None, fallback.clone()),
        ("empty", Some(""), fallback.clone()),
        ("only whitespace", Some("   "), fallback),
        ("set path", Some(r"D:\Local"), PathBuf::from(r"D:\Local")),
    ];
    for (name, value, expected) in cases {
        assert_eq!(local_app_data_from(value.map(OsString::from), home), expected, "{name}");
    }
}
