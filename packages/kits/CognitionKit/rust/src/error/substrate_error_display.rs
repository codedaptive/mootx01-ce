use std::fmt;

use super::SubstrateError;

impl fmt::Display for SubstrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SubstrateError.{}: {}", self.operation, self.detail)
    }
}
