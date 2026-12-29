use super::FactDerivationMigrationError;
use std::fmt;

impl fmt::Display for FactDerivationMigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat(Some(found)) => write!(f, "unsupportedFormat({found})"),
            Self::UnsupportedFormat(None) => f.write_str("unsupportedFormat(nil)"),
            Self::Storage(reason) => f.write_str(reason),
            Self::IncompleteSchema => f.write_str("incompleteSchema"),
        }
    }
}
