// codechi:test zut
use crate::non_empty_path::non_empty_path;
use std::ffi::OsString;
use std::path::PathBuf;

#[test]
fn unset_value_is_none() {
    assert_eq!(non_empty_path(None), None);
}

#[test]
fn empty_value_is_none() {
    assert_eq!(non_empty_path(Some(OsString::from(""))), None);
}

#[test]
fn non_empty_value_is_the_same_path() {
    assert_eq!(
        non_empty_path(Some(OsString::from("/judge/package"))),
        Some(PathBuf::from("/judge/package"))
    );
}

#[test]
fn whitespace_value_is_preserved() {
    assert_eq!(
        non_empty_path(Some(OsString::from("  "))),
        Some(PathBuf::from("  "))
    );
}
