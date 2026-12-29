//! The text of each `OwnerOnlyTargetError`.

use super::OwnerOnlyTargetError;
use std::fmt;

impl fmt::Display for OwnerOnlyTargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("owner-only access list: the entry does not exist"),
            Self::Redirected => {
                f.write_str("owner-only access list: the path is a link, a placeholder or a redirected path")
            }
            Self::NotOwnedByCurrentUser => f.write_str("owner-only access list: the entry belongs to another account"),
            Self::NoAccessLists => f.write_str("owner-only access list: the volume keeps no access lists"),
            Self::Io(error) => error.fmt(f),
        }
    }
}
