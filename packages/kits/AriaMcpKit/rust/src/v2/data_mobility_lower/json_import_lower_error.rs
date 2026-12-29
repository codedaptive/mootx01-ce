use vault_kit::VaultKitError;

use super::vault_import_lower_error::vault_import_lower_error;
use crate::v2::data_mobility::{V2ImportLowerError, V2JsonImportLowerError};

pub(crate) fn json_import_lower_error(failure: VaultKitError) -> V2JsonImportLowerError {
    if let VaultKitError::SeedFileInvalid(message) = failure {
        return V2JsonImportLowerError::InvalidSeed(message);
    }
    match vault_import_lower_error(&failure, failure.to_string()) {
        V2ImportLowerError::Storage { refusal, cause } => {
            V2JsonImportLowerError::Storage { refusal, cause }
        }
        V2ImportLowerError::Unavailable(cause) => V2JsonImportLowerError::Unavailable(cause),
    }
}
