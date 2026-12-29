use crate::record_historical_composite::record_historical_composite;
use std::sync::Arc;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use genius_locus_kit::derivations::DerivationStore;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::hydration::pre_p06_composite_schema;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;

use super::FactDerivationMigrationError;

pub(crate) fn migrate_fact_derivations(
    storage: Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    now_millis: i64,
) -> Result<(), FactDerivationMigrationError> {
    let format = EstateFormatStore::new(Arc::clone(&storage));
    let found = format.read_if_present()
        .map_err(|error| FactDerivationMigrationError::Storage(format!("read format: {error}")))?;
    match found {
        Some(EstateFormatVersion::V1_11) => return Ok(()),
        Some(EstateFormatVersion::V1_10) => {}
        other => return Err(FactDerivationMigrationError::UnsupportedFormat(other)),
    }

    let schema_failure = |operation: &str, error| match error {
        SchemaMigrationError::NotAdmitted(error) => FactDerivationMigrationError::Storage(format!("{operation}: {error}")),
        SchemaMigrationError::Storage(error) => FactDerivationMigrationError::Storage(format!("{operation}: {error}")),
    };
    let derivations = DerivationStore::schema_declaration();
    let bindings = FactDerivationBindingStore::schema_declaration();
    persistence_kit_schema_migrations::migrate_schema(&*storage, &derivations, admission)
        .map_err(|error| schema_failure("derivations", error))?;
    persistence_kit_schema_migrations::migrate_schema(&*storage, &bindings, admission)
        .map_err(|error| schema_failure("bindings", error))?;
    record_historical_composite(storage.as_ref(), pre_p06_composite_schema(), admission)
        .map_err(|error| schema_failure("composite", error))?;

    let derivation_version = storage.current_schema_version_for(&derivations.kit_id)
        .map_err(|error| FactDerivationMigrationError::Storage(format!("derivation version: {error}")))?;
    let binding_version = storage.current_schema_version_for(&bindings.kit_id)
        .map_err(|error| FactDerivationMigrationError::Storage(format!("binding version: {error}")))?;
    if derivation_version < derivations.version || binding_version < bindings.version {
        return Err(FactDerivationMigrationError::IncompleteSchema);
    }
    for table in ["derivation_results", "derivation_result_parts",
                  "derivation_acceptance", "fact_derivation_bindings"] {
        storage.row_store().count(table, None)
            .map_err(|error| FactDerivationMigrationError::Storage(format!("{table}: {error}")))?;
    }
    format.stamp(EstateFormatVersion::V1_11, now_millis)
        .map_err(|error| FactDerivationMigrationError::Storage(format!("stamp: {error}")))
}
