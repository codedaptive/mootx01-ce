// codechi:test zut
use super::denied_facts::DeniedFacts;
use super::denied_open_error::denied_open_error;
use crate::OwnerOnlyTargetError;
use std::io;

const DENIED_TEXT: &str = "owner-only access list: CreateFileW failed: denied";

fn denied() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, DENIED_TEXT)
}

fn wide(path: &str) -> Vec<u16> {
    path.encode_utf16().collect()
}

/// Facts on the named path itself, no reparse bit, a volume that keeps access
/// lists and the process user as owner: every check passes.
fn passing<'a>(path: &'a [u16]) -> DeniedFacts<'a> {
    DeniedFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: path,
        final_path: path,
        volume_flags: Some(0x8),
        owner_is_current_user: Some(true),
    }
}

fn assert_denied_text_kept(result: OwnerOnlyTargetError) {
    match result {
        OwnerOnlyTargetError::Io(error) => {
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
            assert_eq!(error.to_string(), DENIED_TEXT);
        }
        other => panic!("expected Io, got {other:?}"),
    }
}

#[test]
fn multiple_links_with_foreign_owner_are_redirected() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { number_of_links: 2, owner_is_current_user: Some(false), ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::Redirected));
}

#[test]
fn multiple_links_with_unknown_owner_and_volume_are_redirected() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { number_of_links: 2, owner_is_current_user: None, volume_flags: None, ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::Redirected));
}

#[test]
fn reparse_point_with_foreign_owner_is_redirected() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { attributes: 0x400, owner_is_current_user: Some(false), ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::Redirected));
}

#[test]
fn middle_junction_with_foreign_owner_is_redirected() {
    let named = wide(r"\\?\C:\estates\a\db.key");
    let other = wide(r"\\?\C:\Users\other\a\db.key");
    let facts = DeniedFacts { final_path: &other, owner_is_current_user: Some(false), ..passing(&named) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::Redirected));
}

#[test]
fn reparse_point_with_unknown_owner_is_redirected() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { attributes: 0x400, owner_is_current_user: None, ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::Redirected));
}

#[test]
fn unknown_owner_not_redirected_keeps_the_denied_error() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { owner_is_current_user: None, ..passing(&path) };
    assert_denied_text_kept(denied_open_error(Some(&facts), denied()));
}

#[test]
fn unknown_owner_not_redirected_keeps_the_raw_os_error() {
    // Raw 5 is ERROR_ACCESS_DENIED on Windows but EIO on unix hosts, so the
    // kind is checked with `denied()` above and only the code and text here.
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { owner_is_current_user: None, ..passing(&path) };
    let text = io::Error::from_raw_os_error(5).to_string();
    match denied_open_error(Some(&facts), io::Error::from_raw_os_error(5)) {
        OwnerOnlyTargetError::Io(error) => {
            assert_eq!(error.raw_os_error(), Some(5));
            assert_eq!(error.to_string(), text);
        }
        other => panic!("expected Io, got {other:?}"),
    }
}

#[test]
fn foreign_owner_on_a_volume_with_access_lists_is_not_owned_by_current_user() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { owner_is_current_user: Some(false), ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::NotOwnedByCurrentUser));
}

#[test]
fn own_entry_on_a_volume_without_access_lists_is_no_access_lists() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { volume_flags: Some(0), ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::NoAccessLists));
}

#[test]
fn volume_without_access_lists_is_refused_before_foreign_owner() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { volume_flags: Some(0), owner_is_current_user: Some(false), ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::NoAccessLists));
}

#[test]
fn unknown_volume_with_foreign_owner_is_not_owned_by_current_user() {
    let path = wide(r"\\?\C:\estates\db.key");
    let facts = DeniedFacts { volume_flags: None, owner_is_current_user: Some(false), ..passing(&path) };
    assert!(matches!(denied_open_error(Some(&facts), denied()), OwnerOnlyTargetError::NotOwnedByCurrentUser));
}

#[test]
fn own_entry_passing_every_check_keeps_the_denied_error() {
    let path = wide(r"\\?\C:\estates\db.key");
    assert_denied_text_kept(denied_open_error(Some(&passing(&path)), denied()));
}

#[test]
fn unread_facts_keep_the_denied_error() {
    assert_denied_text_kept(denied_open_error(None, denied()));
}

#[test]
fn unread_facts_keep_the_raw_os_error() {
    match denied_open_error(None, io::Error::from_raw_os_error(5)) {
        OwnerOnlyTargetError::Io(error) => assert_eq!(error.raw_os_error(), Some(5)),
        other => panic!("expected Io, got {other:?}"),
    }
}
