// derivation_sync_storage/sync_helpers.rs — the row helpers the lookup, scan, authorizer and observer
// share: the text predicate, the error map, text reads, the validated result
// source and the tombstone change.

use convergence_kit::types::SyncError;
use persistence_kit::*;
use std::collections::BTreeMap;

pub(super) fn equals(table:&str,column:&str,value:&str)->StoragePredicate {
    StoragePredicate::Eq(Column::new(table,column),TypedValue::Text(value.into()))
}
pub(super) fn failure(error: StorageError) -> SyncError {
    let detail = error.to_string();
    match error {
        StorageError::SchemaMismatch { .. } => SyncError::SchemaNewerThanBuild { detail },
        StorageError::FrozenSchemaRequiresMigration { .. }
        | StorageError::StorageLayoutRequiresMigration { .. } => SyncError::SchemaUpgradeRequired { detail },
        _ => SyncError::TransportFailure { detail },
    }
}
pub(super) fn text(values: &BTreeMap<String,TypedValue>, key: &str) -> Option<String> {
    match values.get(key) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        Some(TypedValue::Uuid(id)) => Some(id.to_string()), _ => None,
    }
}
pub(super) fn validated_result_source(values: &BTreeMap<String,TypedValue>) -> Option<String> {
    let TypedValue::Blob(bytes) = values.get("envelope")? else { return None };
    let result: crate::derivations::DerivationResult = crate::derivations::received_json::from_slice(bytes).ok()?;
    if !result.validates_identity().ok()? || text(values,"id").as_ref() != Some(&result.result_id) ||
        text(values,"source_id").as_ref() != Some(&result.work_key.source_revision.source_id) { return None }
    Some(result.work_key.source_revision.source_id)
}
pub(super) fn tombstone(table: &str, id: uuid::Uuid, origin: ChangeOrigin) -> TableChange {
    TableChange { table: table.into(),event: StorageEvent::Delete,row_key:Some(id), values:None,
        hlc:None,origin,changed_columns:None }
}
