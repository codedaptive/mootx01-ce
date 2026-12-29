// The two ledger pairs the 1.4 -> 1.5 capsule rewrites.

use super::StorageLedgerKitIdRename;

/// The two ledger pairs the capsule rewrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageLedgerKitIdRenames {
    /// The vector store's row: `VectorKit` → `SynapseKit`.
    pub vector_store: StorageLedgerKitIdRename,
    /// The representation-claims ledger's row: `VectorKitClaims` → `SynapseKitClaims`.
    pub representation_claims: StorageLedgerKitIdRename,
}
