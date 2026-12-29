//! `DerivationStore` staging: discard an unaccepted result, stage a result and stage a part.

use std::collections::BTreeMap;
use persistence_kit::{IsolationLevel, StorageError, TypedValue};
use crate::derivations::*;
use super::helpers::{blob, equals, outcome_text, row, storage_error, text};

impl DerivationStore {
    /// Removes a staged result and its parts when nothing accepted or filed
    /// it: no acceptance pointer names it and no fact carries it. Fact
    /// publication calls it after every attempt, so a declined, refused,
    /// failed, stale or out-selected publication leaves no staged result; a
    /// result some acceptance or fact names is kept. Results and parts are
    /// sync-transferred, so the delete reaches peers too; a peer whose
    /// acceptance pointed at the result restores its best surviving result
    /// (`restore_best_survivor` in the receiver), and `commit` treats a pointer
    /// left with no survivor as empty. Returns whether it removed the result.
    pub fn discard_unaccepted(&self, result_id: &str) -> Result<bool, DerivationStoreError> {
        if let Some(fault) = &self.discard_fault { fault(result_id)?; }
        let mut removed = false;
        self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            let rows = tx.row_store();
            removed = false;
            if rows.count("derivation_acceptance", Some(&equals("derivation_acceptance","result_id",result_id)))? > 0
                || rows.count("kg_facts", Some(&equals("kg_facts","derivation_result_id",result_id)))? > 0 {
                return Ok(());
            }
            rows.delete("derivation_result_parts", &equals("derivation_result_parts","result_id",result_id))?;
            removed = rows.delete("derivation_results", &equals("derivation_results","id",result_id))? > 0;
            Ok(())
        }).map_err(storage_error)?;
        Ok(removed)
    }

    pub fn stage(&self, result: &DerivationResult) -> Result<(), DerivationStoreError> {
        if !result.validates_identity()? { return Err(DerivationStoreError::Invalid("result identity".into())); }
        let envelope = DerivationIdentity::canonical_data(result)?;
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Text(result.result_id.clone())),
            ("result_digest".into(), TypedValue::Text(result.result_digest.clone())),
            ("work_key_digest".into(), TypedValue::Text(result.work_key.digest()?)),
            ("source_id".into(), TypedValue::Text(result.work_key.source_revision.source_id.clone())),
            ("task_id".into(), TypedValue::Text(result.work_key.task_id.clone())),
            ("quality_profile_id".into(), TypedValue::Text(result.quality_profile_id.clone())),
            ("outcome".into(), TypedValue::Text(outcome_text(result.outcome).into())),
            ("created_at".into(), TypedValue::Int(result.created_at)),
            ("envelope".into(), TypedValue::Blob(envelope.clone())),
        ]);
        let mut collision = false;
        let outcome = self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            let rows = tx.row_store();
            if let Some(existing) = row("derivation_results", &result.result_id, rows.as_ref())? {
                if blob(&existing, "envelope") != Some(&envelope) {
                    collision = true;
                    return Err(StorageError::InvalidQuery { detail: "result identity collision".into() });
                }
                return Ok(());
            }
            rows.insert("derivation_results", values.clone())?;
            Ok(())
        });
        if collision { return Err(DerivationStoreError::Collision(result.result_id.clone())); }
        outcome.map_err(storage_error)
    }

    pub fn stage_part(&self, part: &DerivationResultPart) -> Result<(), DerivationStoreError> {
        if part.part_index < 0 || part.artifact_id.is_empty() || uuid::Uuid::parse_str(&part.result_id).is_err()
            || part.digest != DerivationIdentity::raw_digest(&part.bytes) {
            return Err(DerivationStoreError::Invalid("result part identity".into()));
        }
        let id = part_id(part)?;
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Text(id.clone())),
            ("result_id".into(), TypedValue::Text(part.result_id.clone())),
            ("artifact_id".into(), TypedValue::Text(part.artifact_id.clone())),
            ("part_index".into(), TypedValue::Int(part.part_index)),
            ("digest".into(), TypedValue::Text(part.digest.clone())),
            ("payload".into(), TypedValue::Blob(part.bytes.clone())),
        ]);
        let mut collision = false;
        let outcome = self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            let rows = tx.row_store();
            if let Some(existing) = row("derivation_result_parts", &id, rows.as_ref())? {
                if text(&existing, "digest") != Some(part.digest.as_str()) || blob(&existing, "payload") != Some(&part.bytes) {
                    collision = true;
                    return Err(StorageError::InvalidQuery { detail: "result part collision".into() });
                }
                return Ok(());
            }
            rows.insert("derivation_result_parts", values.clone())?;
            Ok(())
        });
        if collision { return Err(DerivationStoreError::Collision(id)); }
        outcome.map_err(storage_error)
    }
}

fn part_id(part: &DerivationResultPart) -> Result<String,DerivationStoreError> {
    #[derive(serde::Serialize)]
    #[serde(rename_all="camelCase")]
    struct Identity<'a> { result_id: &'a str, artifact_id: &'a str, part_index: i64 }
    let bytes = DerivationIdentity::canonical_data(&Identity { result_id:&part.result_id,artifact_id:&part.artifact_id,part_index:part.part_index })?;
    DerivationIdentity::result_id(&DerivationIdentity::digest("moot.derivation-part.v1",&bytes))
}
