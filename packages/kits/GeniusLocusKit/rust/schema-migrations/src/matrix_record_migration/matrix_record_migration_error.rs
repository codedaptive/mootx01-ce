use genius_locus_kit::matrix::MatrixRecordError;
use persistence_kit::StorageError;
use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;

#[derive(Debug, Clone, PartialEq)]
pub enum MatrixRecordMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(StorageError),
    Matrix(MatrixRecordError),
}

impl std::fmt::Display for MatrixRecordMigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAdmitted(error) => error.fmt(f),
            Self::Storage(error) => error.fmt(f),
            Self::Matrix(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for MatrixRecordMigrationError {}

impl From<SchemaUpgradeNotAdmitted> for MatrixRecordMigrationError {
    fn from(error: SchemaUpgradeNotAdmitted) -> Self {
        Self::NotAdmitted(error)
    }
}

impl From<StorageError> for MatrixRecordMigrationError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl From<MatrixRecordError> for MatrixRecordMigrationError {
    fn from(error: MatrixRecordError) -> Self {
        match error {
            MatrixRecordError::Storage(error) => Self::Storage(error),
            error => Self::Matrix(error),
        }
    }
}
