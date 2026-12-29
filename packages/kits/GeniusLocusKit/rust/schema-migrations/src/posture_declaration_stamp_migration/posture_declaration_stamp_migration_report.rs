//! What one posture-declaration stamp run did.

/// What one run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostureDeclarationStampMigrationReport {
    /// True when this run wrote the 1.19 stamp; false when the estate already
    /// carried it.
    pub stamped: bool,
}
