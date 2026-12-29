use std::fmt;

use super::ContentHashError;

impl fmt::Display for ContentHashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHexLength(len) => {
                write!(f, "expected 64 hex bytes, got {}", len)
            }
            Self::InvalidHexCharacter => {
                write!(f, "invalid hex character in content hash string")
            }
        }
    }
}
