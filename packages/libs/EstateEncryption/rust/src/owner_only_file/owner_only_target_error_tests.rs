// codechi:test zut
use crate::OwnerOnlyTargetError;
use std::io::{self, ErrorKind};

fn assert_error_contract(error: OwnerOnlyTargetError, kind: ErrorKind, text: &str) {
    fn is_std_error<T: std::error::Error>(_: &T) {}
    is_std_error(&error);
    assert_eq!(error.to_string(), text);
    let converted: io::Error = error.into();
    assert_eq!(converted.kind(), kind);
    assert_eq!(converted.to_string(), text);
}

#[test]
fn missing_error_display_and_conversion() {
    assert_error_contract(
        OwnerOnlyTargetError::Missing,
        ErrorKind::NotFound,
        "owner-only access list: the entry does not exist",
    );
}

#[test]
fn redirected_error_display_and_conversion() {
    assert_error_contract(
        OwnerOnlyTargetError::Redirected,
        ErrorKind::Other,
        "owner-only access list: the path is a link, a placeholder or a redirected path",
    );
}

#[test]
fn foreign_owner_error_display_and_conversion() {
    assert_error_contract(
        OwnerOnlyTargetError::NotOwnedByCurrentUser,
        ErrorKind::PermissionDenied,
        "owner-only access list: the entry belongs to another account",
    );
}

#[test]
fn no_access_lists_error_display_and_conversion() {
    assert_error_contract(
        OwnerOnlyTargetError::NoAccessLists,
        ErrorKind::Unsupported,
        "owner-only access list: the volume keeps no access lists",
    );
}

#[test]
fn io_error_display_and_conversion_preserve_inner_kind_and_text() {
    assert_error_contract(
        OwnerOnlyTargetError::Io(io::Error::new(ErrorKind::TimedOut, "injected timeout")),
        ErrorKind::TimedOut,
        "injected timeout",
    );
}
