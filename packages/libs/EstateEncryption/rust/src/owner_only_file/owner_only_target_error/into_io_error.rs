//! `OwnerOnlyTargetError` into the `io::Error` a caller matches on.

use super::OwnerOnlyTargetError;
use std::io;

/// Each refusal as the `io::Error` kind a caller matches on (`NotFound`,
/// `Other`, `PermissionDenied`, `Unsupported`) with the same text; `Io` is
/// its inner error unchanged.
impl From<OwnerOnlyTargetError> for io::Error {
    fn from(error: OwnerOnlyTargetError) -> Self {
        let kind = match error {
            OwnerOnlyTargetError::Missing => io::ErrorKind::NotFound,
            OwnerOnlyTargetError::Redirected => io::ErrorKind::Other,
            OwnerOnlyTargetError::NotOwnedByCurrentUser => io::ErrorKind::PermissionDenied,
            OwnerOnlyTargetError::NoAccessLists => io::ErrorKind::Unsupported,
            OwnerOnlyTargetError::Io(inner) => return inner,
        };
        io::Error::new(kind, error.to_string())
    }
}
