//! What one tombstone shared-rows run did.

/// What one run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TombstoneSharedRowsMigrationReport {
    /// Tombstones that gained bit 16.
    pub marked: usize,
}
