// The grant wire-form hop: rewrites legacy grant rows, then stamps 1.17.

use std::collections::BTreeMap;
use std::sync::Arc;
use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    hydration::component_schemas,
    GrantStore, GrantStoreError,
};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use crate::migrate_unrecorded_schema::migrate_unrecorded_schema;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::{converted_lifetime, converted_scope, GrantWireFormMigrationError, GrantWireFormMigrationReport};

fn failure(e: impl std::fmt::Display) -> GrantWireFormMigrationError {
    GrantWireFormMigrationError::Storage(e.to_string())
}

fn upgrade_grants_schema(storage: &dyn Storage, admission: Option<&SchemaUpgradeAdmission>)
    -> Result<(), GrantWireFormMigrationError> {
    let grants = component_schemas()
        .into_iter()
        .find(|schema| schema.kit_id == "GeniusLocusKit.grants")
        .ok_or_else(|| failure("no component schema for GeniusLocusKit.grants"))?;
    migrate_unrecorded_schema(storage, &grants, locus_kit::schema::SCHEMA_VERSION, admission).map_err(failure)
}

pub fn migrate_grant_wire_form(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<GrantWireFormMigrationReport, GrantWireFormMigrationError> {
    require_schema_upgrade_admission(admission)?;
    let format = EstateFormatStore::new(Arc::clone(&storage));
    match format.read_if_present().map_err(failure)? {
        Some(EstateFormatVersion::V1_17) => return Ok(GrantWireFormMigrationReport::default()),
        Some(EstateFormatVersion::V1_16) => {},
        other => return Err(GrantWireFormMigrationError::UnsupportedFormat(other)),
    }
    upgrade_grants_schema(storage.as_ref(), admission)?;
    GrantStore::new(Arc::clone(&storage)).map_err(|error| match error {
        GrantStoreError::CorruptRow(reason) | GrantStoreError::StorageFailure(reason) => failure(reason),
        GrantStoreError::CorruptIssuedAt { stored_text } => failure(stored_text),
        GrantStoreError::InvalidRevocationTime { text } => failure(text),
        GrantStoreError::LegacyWireForm { fix_it, .. }
        | GrantStoreError::UnconvertedWireForm { fix_it, .. } => failure(fix_it),
    })?;
    let mut report = GrantWireFormMigrationReport::default();
    let rows = storage.row_store().query("grants", None, &[], None, None).map_err(failure)?;
    for row in rows {
        let row_id = match row.values.get("id") {
            Some(TypedValue::Text(text)) => text.clone(),
            Some(other) => format!("{other:?}"),
            None => "<no id>".to_string(),
        };
        let text = |column: &str| match row.values.get(column) {
            Some(TypedValue::Text(text)) => Some(text.clone()),
            _ => None,
        };
        let (Some(id), Some(scope_text), Some(lifetime_text)) =
            (row.values.get("id").cloned(), text("scope_json"), text("lifetime_json")) else {
            report.unreadable_ids.push(row_id);
            continue;
        };
        let (Some(scope), Some(lifetime)) = (converted_scope(&scope_text), converted_lifetime(&lifetime_text)) else {
            report.unreadable_ids.push(row_id);
            continue;
        };
        if scope == scope_text && lifetime == lifetime_text {
            continue;
        }
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("grants", "id"), id), // id-binding: stored-row key
            StoragePredicate::Eq(Column::new("grants", "scope_json"), TypedValue::Text(scope_text)),
            StoragePredicate::Eq(Column::new("grants", "lifetime_json"), TypedValue::Text(lifetime_text)),
        ]);
        let values = BTreeMap::from([
            ("scope_json".to_string(), TypedValue::Text(scope)),
            ("lifetime_json".to_string(), TypedValue::Text(lifetime)),
        ]);
        report.converted += storage.row_store().update("grants", values, &predicate).map_err(failure)?;
    }
    format.stamp(EstateFormatVersion::V1_17, now_millis).map_err(failure)?;
    Ok(report)
}
