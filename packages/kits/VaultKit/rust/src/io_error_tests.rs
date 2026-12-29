// codechi:test zit
use crate::io_error::io_error;
use crate::VaultKitError;
use std::io;

fn message(error: VaultKitError) -> String {
    match error {
        VaultKitError::AdapterError(message) => message,
        other => panic!("expected AdapterError, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn os_error_detail_is_the_strerror_text_alone() {
    let error = io::Error::from_raw_os_error(libc::ENOENT);
    assert_eq!(message(io_error("Cannot open", &error)), "Cannot open: No such file or directory");
}

#[test]
fn non_os_error_detail_is_its_text() {
    let error = io::Error::new(io::ErrorKind::Other, "boom");
    assert_eq!(message(io_error("Cannot open", &error)), "Cannot open: boom");
}
