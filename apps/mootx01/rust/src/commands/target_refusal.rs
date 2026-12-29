//! commands/target_refusal.rs — why the owner-only pass could not open or
//! restrict one target file (S-568).

use std::io;

/// Why a target file could not be opened or restricted. The texts are the
/// ones PersistenceKit's `OwnerOnlyTargetError` displays, so a failure reads
/// the same whichever side reported it.
#[derive(Debug)]
pub(crate) enum TargetRefusal {
    /// The entry does not exist.
    Missing,
    /// The path is a link, a placeholder or a redirected path.
    Redirected,
    /// Another account owns the entry.
    NotOwned,
    /// The entry's volume keeps no access lists (FAT, exFAT).
    NoAccessLists,
    /// Any other failure, as the OS reported it.
    Io(io::Error),
}

impl TargetRefusal {
    /// The refusal as an `io::Error`: `Missing` is `NotFound`, `Redirected`
    /// `Other`, `NotOwned` `PermissionDenied` and `NoAccessLists`
    /// `Unsupported`, each with its text; `Io` is its error, unchanged.
    pub(crate) fn into_io_error(self) -> io::Error {
        let (kind, text) = match self {
            Self::Io(error) => return error,
            Self::Missing => (io::ErrorKind::NotFound, "the entry does not exist"),
            Self::Redirected => (io::ErrorKind::Other, "the path is a link, a placeholder or a redirected path"),
            Self::NotOwned => (io::ErrorKind::PermissionDenied, "the entry belongs to another account"),
            Self::NoAccessLists => (io::ErrorKind::Unsupported, "the volume keeps no access lists"),
        };
        io::Error::new(kind, format!("owner-only access list: {text}"))
    }
}

impl From<persistence_kit::OwnerOnlyTargetError> for TargetRefusal {
    fn from(error: persistence_kit::OwnerOnlyTargetError) -> Self {
        use persistence_kit::OwnerOnlyTargetError as E;
        match error {
            E::Missing => Self::Missing,
            E::Redirected => Self::Redirected,
            E::NotOwnedByCurrentUser => Self::NotOwned,
            E::NoAccessLists => Self::NoAccessLists,
            E::Io(error) => Self::Io(error),
        }
    }
}

#[cfg(test)]
#[path = "target_refusal_tests.rs"]
mod tests;
