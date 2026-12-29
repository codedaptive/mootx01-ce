// codechi:test zut
use super::open_error::open_error;
use crate::OwnerOnlyTargetError;
use std::io;

#[test]
fn file_not_found_open_error_is_missing() {
    assert!(matches!(open_error(io::Error::from_raw_os_error(2)), OwnerOnlyTargetError::Missing));
}

#[test]
fn path_not_found_open_error_is_missing() {
    assert!(matches!(open_error(io::Error::from_raw_os_error(3)), OwnerOnlyTargetError::Missing));
}

#[test]
fn other_open_error_preserves_raw_os_error() {
    match open_error(io::Error::from_raw_os_error(5)) {
        OwnerOnlyTargetError::Io(error) => assert_eq!(error.raw_os_error(), Some(5)),
        other => panic!("expected Io, got {other:?}"),
    }
}
