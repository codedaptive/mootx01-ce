//! What the 1.5 → 1.6 index-composition column-drop capsule left behind.

use genius_locus_kit::estate_format::EstateFormatVersion;

/// What the capsule left behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexCompositionColumnDropMigrationReport {
    /// The `CorpusKitIndexState` ledger version after the replay: the
    /// checkpoint schema version whose layout has no `composition_policy`.
    pub checkpoint_schema_version: i32,
    /// The estate format the capsule stamped.
    pub format: EstateFormatVersion,
}
