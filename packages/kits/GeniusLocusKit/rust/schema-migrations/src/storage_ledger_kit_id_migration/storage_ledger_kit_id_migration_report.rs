// What the 1.4 -> 1.5 capsule found and did for each pair.

use persistence_kit::SchemaKitRenameOutcome;

/// What the capsule found and did for each pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageLedgerKitIdMigrationReport {
    /// The vector store's row.
    pub vector_store: SchemaKitRenameOutcome,
    /// The representation-claims ledger's row.
    pub representation_claims: SchemaKitRenameOutcome,
}
