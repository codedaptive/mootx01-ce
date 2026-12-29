//! `migrate_derivation_coordination`: recovers the result markers and stamps 1.14.

use std::{collections::BTreeMap, sync::Arc};
use genius_locus_kit::{
    derivations::{DerivationResult, DerivationStore},
    estate_format::{EstateFormatStore, EstateFormatVersion},
    hydration::{composite_schema, derivations_v1_schema, pre_p14_composite_schema},
    preferred_worker::PreferredWorkerStore,
};
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use locus_kit_schema_migrations::{upgrade_locus_kit_schema, LocusKitSchemaUpgradeError};
use persistence_kit::{Column, RowStore, Storage, StoragePredicate, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};

use super::DerivationCoordinationMigrationError;

use DerivationCoordinationMigrationError as Error;
fn failure(e: impl std::fmt::Display) -> Error { Error::Storage(e.to_string()) }
fn equals(table: &str, id: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))
}
fn row(rows: &dyn RowStore, table: &str, id: &str) -> Result<Option<BTreeMap<String, TypedValue>>, Error> {
    Ok(rows.query(table, Some(&equals(table, id)), &[], Some(1), None).map_err(failure)?.into_iter().next().map(|r| r.values))
}

fn declare_bindings_and_results(storage: &dyn Storage) -> Result<(), Error> {
    let current = DerivationStore::schema_declaration();
    let bindings = FactDerivationBindingStore::schema_declaration();
    let derivations_ledger = storage.current_schema_version_for(&current.kit_id).map_err(failure)?;
    let bindings_ledger = storage.current_schema_version_for(&bindings.kit_id).map_err(failure)?;
    if derivations_ledger > 0 && bindings_ledger > 0 {
        let derivations = if derivations_ledger == current.version { current } else { derivations_v1_schema() };
        storage.open_existing(&derivations).map_err(failure)?;
        return storage.open_existing(&bindings).map_err(failure);
    }
    let mut frozen = pre_p14_composite_schema();
    // LocusKit declares its own tables, so the frozen composite leaves them out.
    let locus = locus_kit::schema::schema();
    frozen.tables.retain(|table| !locus.tables.iter().any(|owned| owned.name == table.name));
    frozen.indices.retain(|index| !locus.tables.iter().any(|owned| owned.name == index.table));
    let recorded = storage.current_schema_version_for(&frozen.kit_id).map_err(failure)?;
    // No composite ledger (0): keep the built-in version, so open_existing refuses the estate as unmigrated.
    if recorded > 0 { frozen.version = recorded; }
    storage.open_existing(&frozen).map_err(failure)
}

/// Migrates a 1.13 estate to 1.14: climbs LocusKit to schema 21, recovers each bound fact's result
/// marker and stamps 1.14 last. A current stamp is a no-op; any other stamp, or a LocusKit schema
/// below 20, is `UnsupportedFormat`.
pub fn migrate_derivation_coordination(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<(), Error> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    let found = format.read_if_present().map_err(failure)?;
    match found {
        Some(EstateFormatVersion::V1_14) => return Ok(()),
        Some(EstateFormatVersion::V1_13) => {},
        other => return Err(Error::UnsupportedFormat(other)),
    }
    // Format 1.13 carries LocusKit schema 20 and format 1.14 carries 21.
    if storage.current_schema_version_for(locus_kit::schema::KIT_ID).map_err(failure)? < 20 {
        return Err(Error::UnsupportedFormat(found));
    }
    // Only the identity backfill of a schema 10 store consults the resolver, and the check above refuses one.
    upgrade_locus_kit_schema(&*storage, admission, &|_: &str| Default::default(), 21)
        .map_err(|error| match error {
            LocusKitSchemaUpgradeError::NotAdmitted(error) => Error::NotAdmitted(error),
            LocusKitSchemaUpgradeError::LocusKit(error) => failure(error),
        })?;
    persistence_kit_schema_migrations::migrate_schema(
        &*storage,
        &PreferredWorkerStore::schema_declaration(),
        admission,
    )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => Error::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => failure(error),
        })?;
    declare_bindings_and_results(storage.as_ref())?;
    let rows = storage.row_store();
    let bindings = rows.query("fact_derivation_bindings", None, &[], None, None).map_err(failure)?;
    let mut recovered = Vec::new();
    for binding in bindings {
        let b = &binding.values;
        let (Some(TypedValue::Text(fact_id)), Some(TypedValue::Text(result_id))) = (b.get("id"), b.get("result_id")) else {
            return Err(Error::InconsistentBinding("missing binding identity".into()));
        };
        let invalid = || Error::InconsistentBinding(fact_id.clone());
        if result_id.is_empty() { return Err(invalid()); }
        let Some(fact) = row(rows.as_ref(), "kg_facts", fact_id)? else { continue };
        let result_row = row(rows.as_ref(), "derivation_results", result_id)?.ok_or_else(invalid)?;
        let Some(TypedValue::Blob(bytes)) = result_row.get("envelope") else { return Err(invalid()); };
        let result: DerivationResult = serde_json::from_slice(bytes).map_err(failure)?;
        let work_digest = result.work_key.digest().map_err(failure)?;
        let revision = &result.work_key.source_revision;
        let revision_digest = revision.digest().map_err(failure)?;
        let kind_matches = matches!(b.get("content_kind"), Some(TypedValue::Int(kind)) if revision.context_revision == format!("content-kind:{kind}"));
        if !result.validates_identity().map_err(failure)? || result.result_id != *result_id
            || result_row.get("result_digest") != Some(&TypedValue::Text(result.result_digest.clone()))
            || result_row.get("work_key_digest") != Some(&TypedValue::Text(work_digest.clone()))
            || b.get("work_key_digest") != Some(&TypedValue::Text(work_digest))
            || b.get("source_revision_digest") != Some(&TypedValue::Text(revision_digest))
            || fact.get("sourceDrawerID") != Some(&TypedValue::Text(revision.source_id.clone()))
            || result_row.get("source_id") != fact.get("sourceDrawerID")
            || fact.get("sourceDigest") != Some(&TypedValue::Text(revision.content_digest.clone())) || !kind_matches {
            return Err(invalid());
        }
        if let Some(marker) = fact.get("derivation_result_id") {
            if *marker != TypedValue::Null && *marker != TypedValue::Text(result_id.clone()) { return Err(invalid()); }
        }
        recovered.push((fact_id.clone(), result_id.clone()));
    }
    persistence_kit::with_transaction(storage.as_ref(), persistence_kit::IsolationLevel::Serializable, |txn| {
        let rows = txn.row_store();
        for (fact_id, result_id) in &recovered {
            rows.update("kg_facts", BTreeMap::from([("derivation_result_id".into(), TypedValue::Text(result_id.clone()))]),
                &equals("kg_facts", fact_id)).map_err(failure)?;
        }
        Ok(())
    }, failure)?;
    persistence_kit_schema_migrations::migrate_schema(&*storage, &composite_schema(), admission)
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => Error::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => failure(error),
        })?;
    format.stamp(EstateFormatVersion::V1_14, now_millis).map_err(failure)
}
