// codechi:test rit
//! The capsule's pairs are frozen literals and name the vector tier's declared store ids.

use genius_locus_kit_migrations::{StorageLedgerKitIdRename, STORAGE_LEDGER_KIT_ID_RENAMES};

// ---------------------------------------------------------------------------
// §7 The pairs are frozen literals
// ---------------------------------------------------------------------------

#[test]
fn pairs_are_frozen_literals() {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    assert_eq!(
        pairs.vector_store,
        StorageLedgerKitIdRename { from: "VectorKit", to: "SynapseKit" }
    );
    assert_eq!(
        pairs.representation_claims,
        StorageLedgerKitIdRename { from: "VectorKitClaims", to: "SynapseKitClaims" }
    );
}

// ---------------------------------------------------------------------------
// §7 The pairs are frozen literals and the new ids are the stores' ids
// ---------------------------------------------------------------------------

#[test]
fn pairs_target_the_declared_store_ids() {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    // A later rename of the tier breaks this pin on purpose: it needs its
    // own capsule, not an edit to this one.
    assert_eq!(synapsekit::VectorStore::schema_declaration().kit_id, pairs.vector_store.to);
    assert_eq!(
        synapsekit::VectorRepresentationClaims::schema_declaration().kit_id,
        pairs.representation_claims.to
    );
}
