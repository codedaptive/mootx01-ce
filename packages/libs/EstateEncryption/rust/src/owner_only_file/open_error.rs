//! The first classification of a failed `OwnerOnlyTarget::open` open, on the
//! OS error alone: plain comparison, so it is unit-tested on every platform;
//! only Windows builds call it.

use super::owner_only_target_error::OwnerOnlyTargetError;
use std::io;

/// `ERROR_FILE_NOT_FOUND` and `ERROR_PATH_NOT_FOUND`.
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_PATH_NOT_FOUND: i32 = 3;

/// The open's failure: a missing file or a missing folder on the way is
/// `Missing`, anything else is `Io` with the OS error unchanged.
pub(crate) fn open_error(os: io::Error) -> OwnerOnlyTargetError {
    match os.raw_os_error() {
        Some(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => OwnerOnlyTargetError::Missing,
        _ => OwnerOnlyTargetError::Io(os),
    }
}
