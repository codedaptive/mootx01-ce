//! What a registry open's status says about the key: opened, absent, or an
//! error. Pure, so the decision is tested on every host; the Windows key
//! check (`current_user_key_owned_by_current_user`) applies it to its
//! `RegOpenKeyExW` status.

use std::io;

/// `ERROR_SUCCESS`.
const OPENED: i32 = 0;
/// `ERROR_FILE_NOT_FOUND`: the key does not exist. A missing parent path
/// (`ERROR_PATH_NOT_FOUND`) is not this, so it stays an error.
const ABSENT: i32 = 2;

/// `Ok(true)` when the key was opened, `Ok(false)` when it does not exist,
/// and any other status as its raw OS error.
pub(crate) fn registry_open_outcome(status: i32) -> io::Result<bool> {
    match status {
        OPENED => Ok(true),
        ABSENT => Ok(false),
        other => Err(io::Error::from_raw_os_error(other)),
    }
}
