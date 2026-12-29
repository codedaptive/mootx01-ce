use super::*;

impl std::fmt::Display for SensitivityRetractionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingRowIdentifier { table } => write!(f, "missing row identifier in {table}"),
            Self::StreamTerminated { table, row_key } => write!(f, "retraction stream terminated for {table}.{row_key}"),
            Self::Storage(error) => write!(f, "retraction scan failed: {error}"),
        }
    }
}
