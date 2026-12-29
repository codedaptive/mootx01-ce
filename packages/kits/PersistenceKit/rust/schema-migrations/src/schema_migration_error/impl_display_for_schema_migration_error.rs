use crate::SchemaMigrationError;
use std::fmt;

impl fmt::Display for SchemaMigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(error) => error.fmt(f),
        }
    }
}
