use persistence_kit::{maintenance::MaintenanceError, StorageError};
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum VacuumPendingError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(StorageError),
    Maintenance(MaintenanceError),
}

impl fmt::Display for VacuumPendingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(error) => error.fmt(f),
            Self::Maintenance(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for VacuumPendingError {}

impl From<StorageError> for VacuumPendingError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}
