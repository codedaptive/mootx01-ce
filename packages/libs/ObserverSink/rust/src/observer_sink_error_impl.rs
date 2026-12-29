use std::fmt;

use persistence_kit::StorageError;

use crate::ObserverSinkError;

impl From<StorageError> for ObserverSinkError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl fmt::Display for ObserverSinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MigrationRequired { stored, required } => write!(
                f,
                "ObserverSink stats store schema version {stored} is below {required}; run mootx01 upgrade"
            ),
            Self::Storage(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ObserverSinkError {}
