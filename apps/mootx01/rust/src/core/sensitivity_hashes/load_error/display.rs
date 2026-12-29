//! The text of a `LoadError`.

use std::fmt;

use super::LoadError;

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Corrupt(why) => write!(f, "the sensitivity password file is corrupt ({why})"),
            LoadError::Io(e) => write!(f, "the sensitivity password file could not be read ({e})"),
        }
    }
}
