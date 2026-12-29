// codechi:test zut
use std::io;

use super::os_error_text;

/// The text equals C's strerror for an OS error, and the message itself otherwise.
#[test]
fn os_error_text_is_strerror_or_the_message() {
    let mut rows = vec![(io::Error::new(io::ErrorKind::Other, "custom text"), "custom text")];
    // macOS and Linux strerror texts for EACCES (13) and EISDIR (21).
    #[cfg(unix)]
    rows.extend([
        (io::Error::from_raw_os_error(13), "Permission denied"),
        (io::Error::from_raw_os_error(21), "Is a directory"),
    ]);
    for (error, expected) in rows {
        assert_eq!(os_error_text(&error), expected, "for {error:?}");
    }
}
