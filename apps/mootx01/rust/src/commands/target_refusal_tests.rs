// codechi:test rit
use std::io::{self, ErrorKind};

use super::TargetRefusal;

#[test]
fn refusal_variants_map_to_contract_io_errors() {
    for (refusal, kind, message) in [
        (TargetRefusal::Missing, ErrorKind::NotFound, "owner-only access list: the entry does not exist"),
        (TargetRefusal::Redirected, ErrorKind::Other, "owner-only access list: the path is a link, a placeholder or a redirected path"),
        (TargetRefusal::NotOwned, ErrorKind::PermissionDenied, "owner-only access list: the entry belongs to another account"),
        (TargetRefusal::NoAccessLists, ErrorKind::Unsupported, "owner-only access list: the volume keeps no access lists"),
    ] {
        let error = refusal.into_io_error();
        assert_eq!(error.kind(), kind);
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn io_refusal_preserves_the_original_os_error() {
    let original = io::Error::from_raw_os_error(2);
    let kind = original.kind();
    let message = original.to_string();
    let error = TargetRefusal::Io(original).into_io_error();
    assert_eq!(error.raw_os_error(), Some(2));
    assert_eq!(error.kind(), kind);
    assert_eq!(error.to_string(), message);
}

#[test]
fn persistence_target_error_maps_all_five_variants() {
    use persistence_kit::OwnerOnlyTargetError;
    for (source, kind, message) in [
        (OwnerOnlyTargetError::Missing, ErrorKind::NotFound, "owner-only access list: the entry does not exist"),
        (OwnerOnlyTargetError::Redirected, ErrorKind::Other, "owner-only access list: the path is a link, a placeholder or a redirected path"),
        (OwnerOnlyTargetError::NotOwnedByCurrentUser, ErrorKind::PermissionDenied, "owner-only access list: the entry belongs to another account"),
        (OwnerOnlyTargetError::NoAccessLists, ErrorKind::Unsupported, "owner-only access list: the volume keeps no access lists"),
        (OwnerOnlyTargetError::Io(io::Error::new(ErrorKind::BrokenPipe, "original error")), ErrorKind::BrokenPipe, "original error"),
    ] {
        let error = TargetRefusal::from(source).into_io_error();
        assert_eq!(error.kind(), kind);
        assert_eq!(error.to_string(), message);
    }
}
