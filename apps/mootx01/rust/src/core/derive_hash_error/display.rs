//! The text of a `DeriveHashError`.

use super::DeriveHashError;
use std::fmt;

impl fmt::Display for DeriveHashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeriveHashError::NoDerivedKey => {
                f.write_str("the password hash could not be derived: PBKDF2 returned no key")
            }
        }
    }
}

#[cfg(test)]
#[path = "display_tests.rs"]
mod tests;
