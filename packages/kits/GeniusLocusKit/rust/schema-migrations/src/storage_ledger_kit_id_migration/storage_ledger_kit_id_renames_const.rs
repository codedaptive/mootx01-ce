// The ledger pairs, read from the SynapseKit constants that own the ids.

use synapsekit::{VectorRepresentationClaims, VectorStore};

use super::{StorageLedgerKitIdRename, StorageLedgerKitIdRenames};

/// The pairs, read from the SynapseKit constants that own the ids: the first
/// former id of each store (the VectorKit → SynapseKit rename) to its current
/// id. One source of the pair for the capsule and for the stores' own
/// open-time rename (`prepare_schema_ledger`).
pub const STORAGE_LEDGER_KIT_ID_RENAMES: StorageLedgerKitIdRenames = StorageLedgerKitIdRenames {
    vector_store: StorageLedgerKitIdRename {
        from: VectorStore::FORMER_KIT_IDS[0],
        to: VectorStore::KIT_ID,
    },
    representation_claims: StorageLedgerKitIdRename {
        from: VectorRepresentationClaims::FORMER_KIT_IDS[0],
        to: VectorRepresentationClaims::KIT_ID,
    },
};
