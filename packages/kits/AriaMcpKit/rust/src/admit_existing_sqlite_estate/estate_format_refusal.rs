use genius_locus_kit::estate_format::EstateFormatError;
use genius_locus_kit_migrations::MigrationChainError;

pub(crate) fn estate_format_refusal(error: &EstateFormatError) -> MigrationChainError {
    match error {
        EstateFormatError::MigrationRequired { cause, .. } => {
            MigrationChainError::MigrationRequired { cause: cause.clone() }
        }
        EstateFormatError::Unsupported { found, current } => {
            MigrationChainError::UnsupportedFuture { found: *found, current: *current }
        }
        EstateFormatError::BelowCompiledFloor { .. } => MigrationChainError::from(error.clone()),
        EstateFormatError::Storage(_) => MigrationChainError::from(error.clone()),
    }
}
