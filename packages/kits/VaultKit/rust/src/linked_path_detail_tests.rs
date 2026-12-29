// codechi:test zit
use crate::linked_path_detail::LINKED_PATH_DETAIL;

#[test]
fn linked_path_detail_is_the_expected_text() {
    assert_eq!(LINKED_PATH_DETAIL, "Too many levels of symbolic links");
}

#[cfg(unix)]
#[test]
fn linked_path_detail_matches_unix_eloop_refusal() {
    use crate::io_error::io_error;
    use crate::VaultKitError;
    use std::io;

    let error = io_error(
        "Cannot open the export manifest lock",
        &io::Error::from_raw_os_error(libc::ELOOP),
    );
    match error {
        VaultKitError::AdapterError(message) => {
            assert_eq!(message, format!("Cannot open the export manifest lock: {LINKED_PATH_DETAIL}"));
        }
        other => panic!("expected AdapterError, got {other:?}"),
    }
}
