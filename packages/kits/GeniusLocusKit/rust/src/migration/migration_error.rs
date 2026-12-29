// migration_error.rs: the migration API's error enum and its Display form.

/// Errors produced by the migration API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationError {
    /// The external corpus could not be read or decoded.
    CorpusUnreadable { reason: String },
    /// A capture was attempted on a stopped `ParallelRunHandle`.
    ParallelRunStopped,
    /// The referenced estate (target or source mirror) is not open in
    /// the coordinator. Raised for both target-unavailable and
    /// source-side mirror-failure paths.
    TargetEstateNotOpen,
}

impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationError::CorpusUnreadable { reason } => {
                write!(f, "MigrationError.corpusUnreadable: {}", reason)
            }
            MigrationError::ParallelRunStopped => {
                write!(
                    f,
                    "MigrationError.parallelRunStopped: capture attempted on a stopped parallel run handle"
                )
            }
            MigrationError::TargetEstateNotOpen => {
                write!(
                    f,
                    "MigrationError.targetEstateNotOpen: target estate is not open in this kit"
                )
            }
        }
    }
}

impl std::error::Error for MigrationError {}
