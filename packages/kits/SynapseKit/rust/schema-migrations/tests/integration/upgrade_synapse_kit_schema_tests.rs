// codechi:test zit

use crate::support::sqlite_estate::{
    assert_generation_three, declaration, has_generation_index, ledger, versions, UpgradeEstate, GENERATION_INDEX,
};
use persistence_kit::{SchemaDeclaration, Storage, StorageError};
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, SchemaUpgradeNotAdmitted};
use synapse_kit_schema_migrations::{upgrade_synapse_kit_schema, SynapseKitSchemaUpgradeError, SynapseKitSchemaUpgradeReport};
use synapsekit::{SynapseKitError, VectorRepresentationClaims, VectorStore};

#[test]
fn upgrade_preserves_generation() {
    for kit_id in ["VectorKit", "SynapseKit"] {
        let estate = UpgradeEstate::new();
        let storage = estate.seed(kit_id, 6);
        assert!(!has_generation_index(&storage), "{kit_id}");
        let report = upgrade_synapse_kit_schema(&storage, Some(&mint_schema_upgrade_admission()));
        assert_eq!(
            report,
            Ok(SynapseKitSchemaUpgradeReport {
                vector_store: declaration("SynapseKit", 6, 7),
                claims: declaration("SynapseKitClaims", 1, 1),
            }),
            "{kit_id}"
        );
        assert_eq!(
            ledger(&storage),
            versions([("SynapseKit", 7), ("VectorKit", 0), ("SynapseKitClaims", 1), ("VectorKitClaims", 0)]),
            "{kit_id}"
        );
        assert_generation_three(&storage);
        assert!(has_generation_index(&storage), "{kit_id}");
        storage.open(&VectorStore::schema_declaration()).expect("open upgraded store");
        storage.close().expect("close");
    }
}

#[test]
fn conflicting_rows_stay_in_place() {
    let estate = UpgradeEstate::new();
    let storage = estate.seed("VectorKit", 7);
    storage.open(&SchemaDeclaration::new("SynapseKit", 7, vec![])).expect("seed current-id row");
    let report = upgrade_synapse_kit_schema(&storage, Some(&mint_schema_upgrade_admission()))
        .expect("upgrade conflicted ledger");
    assert_eq!(report.vector_store, declaration("SynapseKit", 7, 7));
    assert_eq!(
        ledger(&storage),
        versions([("SynapseKit", 7), ("VectorKit", 7), ("SynapseKitClaims", 1), ("VectorKitClaims", 0)])
    );
    assert_generation_three(&storage);
    storage.close().expect("close");
}

#[test]
fn missing_admission_leaves_former_rows_untouched() {
    let estate = UpgradeEstate::new();
    let storage = estate.seed("VectorKit", 6);
    assert_eq!(
        upgrade_synapse_kit_schema(&storage, None),
        Err(SynapseKitSchemaUpgradeError::NotAdmitted(SchemaUpgradeNotAdmitted))
    );
    assert_eq!(
        ledger(&storage),
        versions([("SynapseKit", 0), ("VectorKit", 6), ("SynapseKitClaims", 0), ("VectorKitClaims", 1)])
    );
    assert!(!has_generation_index(&storage));
    assert_generation_three(&storage);
    storage.close().expect("close");
}

#[test]
fn newer_store_is_refused_with_schema_mismatch() {
    let estate = UpgradeEstate::new();
    let storage = estate.seed("SynapseKit", 8);
    assert_eq!(
        upgrade_synapse_kit_schema(&storage, Some(&mint_schema_upgrade_admission())),
        Err(SynapseKitSchemaUpgradeError::Store(SynapseKitError::SchemaStoreFailed(
            StorageError::SchemaMismatch { expected: 7, actual: 8 }
        )))
    );
    assert_eq!(
        ledger(&storage),
        versions([("SynapseKit", 8), ("VectorKit", 0), ("SynapseKitClaims", 1), ("VectorKitClaims", 0)])
    );
    assert_generation_three(&storage);
    storage.close().expect("close");
}

#[test]
fn current_store_runs_no_ddl() {
    let estate = UpgradeEstate::new();
    let storage = estate.storage();
    storage.open(&VectorStore::schema_declaration()).expect("open vector store");
    storage.open(&VectorRepresentationClaims::schema_declaration()).expect("open claims");
    let mut report = None;
    let mut index_inside = None;
    storage
        .with_indices_dropped(&[GENERATION_INDEX], &mut || {
            report = Some(upgrade_synapse_kit_schema(&storage, Some(&mint_schema_upgrade_admission())));
            index_inside = Some(has_generation_index(&storage));
            Ok(())
        })
        .expect("indices dropped block");
    assert_eq!(
        report,
        Some(Ok(SynapseKitSchemaUpgradeReport {
            vector_store: declaration("SynapseKit", 7, 7),
            claims: declaration("SynapseKitClaims", 1, 1),
        }))
    );
    assert_eq!(index_inside, Some(false));
    assert_eq!(
        ledger(&storage),
        versions([("SynapseKit", 7), ("VectorKit", 0), ("SynapseKitClaims", 1), ("VectorKitClaims", 0)])
    );
    storage.open(&VectorStore::schema_declaration()).expect("reopen vector store");
    storage.close().expect("close");
}

#[test]
fn missing_declarations_stay_absent() {
    let estate = UpgradeEstate::new();
    let storage = estate.storage();
    storage.open(&SchemaDeclaration::new("OtherKit", 1, vec![])).expect("open other kit");
    assert_eq!(
        upgrade_synapse_kit_schema(&storage, Some(&mint_schema_upgrade_admission())),
        Ok(SynapseKitSchemaUpgradeReport {
            vector_store: declaration("SynapseKit", 0, 0),
            claims: declaration("SynapseKitClaims", 0, 0),
        })
    );
    assert_eq!(storage.table_exists("vectors"), Ok(false));
    assert_eq!(storage.table_exists("vector_rep_claims"), Ok(false));
    storage.close().expect("close");
}
