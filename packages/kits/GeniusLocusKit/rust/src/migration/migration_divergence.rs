// migration_divergence.rs: one corpus entry the estate could not recall.

/// A single entry from an `ExternalCorpus` that could not be recalled
/// from the estate during `verify_migration`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationDivergence {
    /// The `ExternalEntry.id` of the entry that could not be recalled.
    pub entry_id: String,
    /// A human-readable description of the failure.
    pub reason: String,
}

impl MigrationDivergence {
    pub fn new(entry_id: impl Into<String>, reason: impl Into<String>) -> Self {
        MigrationDivergence {
            entry_id: entry_id.into(),
            reason: reason.into(),
        }
    }
}
