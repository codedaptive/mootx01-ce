use super::SharedContentMigrationError;
use std::fmt;

impl fmt::Display for SharedContentMigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::StorageFailure { reason, .. } | Self::VerificationFailed { reason } => f.write_str(reason),
            Self::MigrationParked { error, .. } => f.write_str(error),
            other => f.write_str(&other.brief_description()),
        }
    }
}
