//! `impl fmt::Display for UsageError`: prints the carried message.

use std::fmt;

use super::UsageError;

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
