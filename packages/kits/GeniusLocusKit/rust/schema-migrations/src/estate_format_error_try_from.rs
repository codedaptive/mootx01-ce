use crate::MigrationChainError;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion};

impl TryFrom<MigrationChainError> for EstateFormatError {
    type Error = MigrationChainError;

    fn try_from(error: MigrationChainError) -> Result<Self, Self::Error> {
        match error {
            MigrationChainError::BelowCompiledFloor { found, floor } => Ok(Self::BelowCompiledFloor { found, floor }),
            MigrationChainError::UnsupportedFuture { found, current } => Ok(Self::Unsupported { found, current }),
            MigrationChainError::MigrationRequired { cause } =>
                Ok(Self::MigrationRequired { current: EstateFormatVersion::CURRENT, cause }),
            other => Err(other),
        }
    }
}
