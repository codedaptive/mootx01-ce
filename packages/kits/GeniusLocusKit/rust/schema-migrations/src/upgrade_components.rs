use crate::migrate_unrecorded_schema::migrate_unrecorded_schema;
use crate::{require_schema_upgrade_admission, MigrationChainError};
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use genius_locus_kit::hydration::{component_schemas, composite_schema};
use genius_locus_kit::matrix::MatrixRecordStore;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::{SchemaLedgerVersion, Storage, StorageError};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError, SchemaUpgradeAdmission};
use synapsekit::{VectorRepresentationClaims, VectorStore};

const MATRIX_KIT: &str = "GeniusLocusKitMatrixRecords";

pub(crate) fn validate_unrecorded_matrix(storage: &dyn Storage) -> Result<bool, MigrationChainError> {
    let failure = |error: StorageError| MigrationChainError::Storage(format!("{MATRIX_KIT} schema: {error}"));
    if storage.schema_ledger_version_for(MATRIX_KIT).map_err(failure)? != SchemaLedgerVersion::Version(0) {
        return Ok(false);
    }
    let mut matrix = MatrixRecordStore::schema_declaration();
    let mut any_present = false;
    let mut first_missing = None;
    for table in &matrix.tables {
        if storage.table_exists(&table.name).map_err(failure)? {
            any_present = true;
        } else {
            first_missing.get_or_insert(&table.name);
        }
    }
    if !any_present {
        return Ok(false);
    }
    if let Some(name) = first_missing {
        return Err(failure(StorageError::ConstraintViolation {
            detail: format!("frozen schema is incomplete: {name}"),
        }));
    }
    matrix.version = 0;
    storage.open_existing_for_upgrade(&matrix).map_err(failure)?;
    Ok(true)
}

pub(crate) fn upgrade_components(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
    adopt_matrix: bool,
) -> Result<(), MigrationChainError> {
    require_schema_upgrade_admission(admission)?;
    let mut other_kits = vec![
        locus_kit::schema::schema().kit_id,
        FactDerivationBindingStore::schema_declaration().kit_id,
        FactCanonicalValueStore::schema_declaration().kit_id,
        VectorStore::schema_declaration().kit_id,
        VectorRepresentationClaims::schema_declaration().kit_id,
        corpus_kit::attached_declaration().kit_id,
        WingLexiconStore::payload_schema_declaration().kit_id,
    ];
    other_kits.extend(corpus_kit::attached_component_declarations().into_iter().map(|component| component.kit_id));
    let composite = composite_schema();
    let stored = storage
        .current_schema_version_for(&composite.kit_id)
        .map_err(|error| MigrationChainError::Storage(format!("{} schema: {error}", composite.kit_id)))?;
    let composite_behind = stored > 0 && stored < composite.version;
    let owned = component_schemas()
        .into_iter()
        .filter(|component| !other_kits.contains(&component.kit_id));
    for schema in owned.chain(composite_behind.then_some(composite)) {
        let result = if adopt_matrix && schema.kit_id == MATRIX_KIT {
            migrate_unrecorded_schema(storage, &schema, schema.version, admission)
        } else {
            migrate_schema(storage, &schema, admission)
        };
        result.map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => MigrationChainError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => {
                MigrationChainError::Storage(format!("{} schema: {error}", schema.kit_id))
            }
        })?;
    }
    Ok(())
}
