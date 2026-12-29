//! `DatasetFilingError`: Filing-stage errors preserve the dataset caller's established diagnostics
//! while keeping table creation, append rollback, and handle capture at the GLK boundary.

/// Filing-stage errors preserve the dataset caller's established diagnostics
/// while keeping table creation, append rollback, and handle capture at the
/// GLK boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetFilingError {
    StorageUnavailable(String),
    CreateFailed(String),
    AppendFailed(String),
    HandleFailed(String),
}

impl std::fmt::Display for DatasetFilingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StorageUnavailable(detail)
            | Self::CreateFailed(detail)
            | Self::AppendFailed(detail)
            | Self::HandleFailed(detail) => f.write_str(detail),
        }
    }
}

impl std::error::Error for DatasetFilingError {}
