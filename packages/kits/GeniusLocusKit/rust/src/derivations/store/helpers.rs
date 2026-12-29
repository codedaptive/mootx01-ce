//! Row and identity helpers shared by the derivation store's pieces.

use persistence_kit::{Column, RowStore, StorageError, StoragePredicate, StorageRow, TypedValue};
use crate::derivations::*;

pub(super) fn storage_error(error: StorageError) -> DerivationStoreError { DerivationStoreError::Storage(error.to_string()) }
pub(super) fn equals(table: &str, column: &str, value: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table,column),TypedValue::Text(value.into()))
}
pub(super) fn row(table: &str, id: &str, rows: &dyn RowStore) -> Result<Option<StorageRow>,StorageError> {
    Ok(rows.query(table,Some(&equals(table,"id",id)),&[],Some(1),None)?.into_iter().next())
}
pub(super) fn text<'a>(row: &'a StorageRow, key: &str) -> Option<&'a str> {
    if let Some(TypedValue::Text(value)) = row.get(key) { Some(value) } else { None }
}
pub(super) fn integer(row: &StorageRow, key: &str) -> Option<i64> {
    if let Some(TypedValue::Int(value)) = row.get(key) { Some(*value) } else { None }
}
pub(super) fn blob<'a>(row: &'a StorageRow, key: &str) -> Option<&'a Vec<u8>> {
    if let Some(TypedValue::Blob(value)) = row.get(key) { Some(value) } else { None }
}
pub(super) fn source_disposition(result: &DerivationResult, source: &DerivationSourceSnapshot) -> Option<DerivationDisposition> {
    if !source.eligible || !source.authorized { return Some(DerivationDisposition::Refused); }
    if source.revision != result.work_key.source_revision || source.revision.content_digest != DerivationIdentity::content_digest(&source.text) {
        return Some(DerivationDisposition::Stale);
    }
    None
}
pub(super) fn acceptance_id(work_digest: &str) -> Result<String,DerivationStoreError> {
    DerivationIdentity::result_id(&DerivationIdentity::digest("moot.derivation-acceptance.v1",work_digest.as_bytes()))
}
pub(super) fn outcome_text(outcome: DerivationOutcome) -> &'static str {
    match outcome {
        DerivationOutcome::CompleteWithResults => "complete_with_results",
        DerivationOutcome::CompleteEmpty => "complete_empty",
        DerivationOutcome::FilteredNegative => "filtered_negative",
        DerivationOutcome::Partial => "partial",
        DerivationOutcome::Rejected => "rejected",
        DerivationOutcome::Failed => "failed",
        DerivationOutcome::Unsupported => "unsupported",
    }
}
