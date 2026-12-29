use super::{corpus_error, row_key};
use crate::bundle_store::scrub_source_in;
use crate::erasure_store::{self, erasure_uuid};
use crate::sync_engine_state_store::{retire_chunk_keys_in, CorpusSyncEngineKind};
use persistence_kit::{StorageError, StorageResult, StorageTransaction, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

/// An inbound erasure row, read and checked before anything is written.
pub(super) struct Erasure {
    pub(super) id: Uuid,
    source_id: String,
    stamp: substrate_types::hlc::HLC,
}

impl Erasure {
    /// Read the row's source, stamp and key. Refused when a field is missing or unreadable,
    /// or when `id` is not the key of this source and this fact's own stamp.
    pub(super) fn read(values: &BTreeMap<String, TypedValue>) -> StorageResult<Self> {
        let refuse = |detail: &str| StorageError::ConstraintViolation { detail: format!("inbound corpus_erasures row: {detail}") };
        let source_id = match values.get("source_id") {
            Some(TypedValue::Text(source_id)) => source_id.clone(),
            _ => return Err(refuse("source_id is not text")),
        };
        let stamp = erasure_store::row_stamp(values).ok_or_else(|| refuse("stamp columns are not integers"))?;
        let id = erasure_uuid(&source_id, stamp);
        match values.get("id").and_then(row_key) {
            Some(sent) if sent == id => {}
            _ => return Err(refuse("id is not the source's erasure key")),
        }
        Ok(Erasure { id, source_id, stamp })
    }

    /// Insert the immutable fact if absent, fold the source frontier, then scrub and
    /// retire exactly its covered keys in this transaction. Duplicate delivery still
    /// retries the scrub and retirement without rewriting any existing fact.
    pub(super) fn apply(&self, txn: &dyn StorageTransaction, engines: &[CorpusSyncEngineKind]) -> StorageResult<substrate_types::hlc::HLC> {
        let rows = txn.row_store();
        let stored = erasure_store::merge_into(rows.as_ref(), &self.source_id, self.stamp, erasure_store::Write::Sync)
            .map_err(corpus_error)?;
        let covered = crate::bundle_store::covered_source_chunk_ids_in(rows.as_ref(), &self.source_id, stored).map_err(corpus_error)?;
        scrub_source_in(rows.as_ref(), &self.source_id, stored).map_err(corpus_error)?;
        retire_chunk_keys_in(txn, engines, &covered)?;
        Ok(stored)
    }
}
