// migration_verification.rs: the result of `verify_migration`.

use super::MigrationDivergence;

/// The result of `verify_migration`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationVerification {
    /// Every corpus entry was recalled from the estate.
    Identical,
    /// One or more corpus entries could not be recalled.
    Diverged(Vec<MigrationDivergence>),
}
