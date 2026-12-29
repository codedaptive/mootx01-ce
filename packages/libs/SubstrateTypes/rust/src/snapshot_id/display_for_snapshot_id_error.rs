use std::fmt;

use super::SnapshotIdError;

impl fmt::Display for SnapshotIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUUID(s) => write!(f, "invalid UUID string: {}", s),
        }
    }
}
