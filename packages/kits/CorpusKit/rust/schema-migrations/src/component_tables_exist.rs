use corpus_kit::schema_upgrade_seam::store_unavailable;
use corpus_kit::{CorpusKitError, CorpusKitResult};
use persistence_kit::{SchemaDeclaration, Storage};

/// Whether the store holds the tables `component` declares: true for all of them, false for
/// none. `MigrationRequired` with stored version 0 when it holds only some: stamping would vouch
/// for a missing table, and PersistenceKit does not create a kit with no ledger row over tables
/// that exist.
pub(crate) fn component_tables_exist(
    storage: &dyn Storage,
    component: &SchemaDeclaration,
) -> CorpusKitResult<bool> {
    let mut present = 0;
    for table in &component.tables {
        let exists = storage
            .table_exists(&table.name)
            .map_err(|e| store_unavailable(&format!("corpus migrate {}", component.kit_id), e))?;
        if exists {
            present += 1;
        }
    }
    if present != 0 && present != component.tables.len() {
        return Err(CorpusKitError::MigrationRequired { stored: 0, required: component.version });
    }
    Ok(present > 0)
}
