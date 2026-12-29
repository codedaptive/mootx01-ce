// codechi:test zut
// Win32 registry open statuses distinguish a missing key from other errors.
use super::registry_open_outcome::registry_open_outcome;

#[test]
fn success_means_key_opened() {
    assert!(registry_open_outcome(0).unwrap());
}

#[test]
fn file_not_found_means_no_key() {
    assert!(!registry_open_outcome(2).unwrap());
}

#[test]
fn access_denied_preserves_raw_error() {
    assert_eq!(registry_open_outcome(5).unwrap_err().raw_os_error(), Some(5));
}

#[test]
fn path_not_found_is_an_error_not_a_missing_key() {
    assert_eq!(registry_open_outcome(3).unwrap_err().raw_os_error(), Some(3));
}

#[test]
fn key_deleted_preserves_raw_error() {
    assert_eq!(registry_open_outcome(1018).unwrap_err().raw_os_error(), Some(1018));
}
