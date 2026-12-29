use crate::estate_types::EstateError;
use std::path::Path;

pub(super) fn store_error(path: &Path, cause: impl std::fmt::Display) -> EstateError {
    EstateError::IdentityKeyStore(format!("{}: {cause}", path.display()))
}
