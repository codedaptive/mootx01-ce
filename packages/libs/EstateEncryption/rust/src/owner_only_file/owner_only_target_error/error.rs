//! `OwnerOnlyTargetError` as a `std::error::Error`; `Io`'s source is its inner
//! error.

use super::OwnerOnlyTargetError;

impl std::error::Error for OwnerOnlyTargetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}
