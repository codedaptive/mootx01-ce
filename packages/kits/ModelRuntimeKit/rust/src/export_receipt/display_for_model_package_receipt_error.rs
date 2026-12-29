use std::fmt;
use super::ModelPackageReceiptError;

impl fmt::Display for ModelPackageReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(message) | Self::Invalid(message) | Self::Tampered(message) => f.write_str(message),
        }
    }
}
