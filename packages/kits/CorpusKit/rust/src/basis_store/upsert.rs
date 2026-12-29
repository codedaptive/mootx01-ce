use super::{BasisStore, PersistedBasis};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, IsolationLevel, RowStore, StorageError, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

impl BasisStore {
    /// Insert or replace the basis for a provider key.
    ///
    /// The blob is split into chunks of at most `chunk_byte_limit` bytes. All
    /// existing parts for (model_id, model_version) are deleted, then the
    /// metadata row and fresh parts are written, within a single serializable
    /// transaction.
    pub fn upsert(&self, row: &PersistedBasis) -> CorpusKitResult<()> {
        let limit = self.chunk_byte_limit;
        self.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                let rows = txn.row_store();
                write_basis_into(&rows, row, limit)
                    .map_err(|e| StorageError::BackendError {
                        underlying: format!("{e:?}"),
                    })
            })
            .map_err(|e| store_unavailable("basis upsert", e))
    }

    /// Transaction-scoped variant: write through the CALLER's row store so
    /// the basis parts and metadata row commit atomically with sibling writes (e.g. a basis and its counts).
    /// The caller is responsible for transaction scoping.
    pub fn upsert_into(
        &self,
        row: &PersistedBasis,
        row_store: &Arc<dyn RowStore>,
    ) -> CorpusKitResult<()> {
        write_basis_into(row_store, row, self.chunk_byte_limit)
    }
}

fn write_basis_into(
    row_store: &Arc<dyn RowStore>,
    row: &PersistedBasis,
    chunk_byte_limit: usize,
) -> CorpusKitResult<()> {
    let key_pred = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("corpus_provider_basis", "model_id"),
            TypedValue::Text(row.model_id.clone()),
        ),
        StoragePredicate::Eq(
            Column::new("corpus_provider_basis", "model_version"),
            TypedValue::Text(row.model_version.clone()),
        ),
    ]);
    row_store
        .delete("corpus_provider_basis", &key_pred)
        .map_err(|e| store_unavailable("basis write parts delete", e))?;

    let metadata: BTreeMap<String, TypedValue> = BTreeMap::from([
        ("model_id".into(), TypedValue::Text(row.model_id.clone())),
        ("model_version".into(), TypedValue::Text(row.model_version.clone())),
        ("trained_at".into(), TypedValue::Timestamp(row.trained_at_secs * 1000)),
        ("trained_chunk_count".into(), TypedValue::Int(row.trained_chunk_count as i64)),
    ]);
    row_store
        .upsert(
            "corpus_provider_basis_meta",
            metadata.clone(),
            &["model_id".to_string(), "model_version".to_string()],
        )
        .map_err(|e| store_unavailable("basis write meta", e))?;

    let insert_part = |index: usize, bytes: &[u8], step: &str| {
        let mut values = metadata.clone();
        values.insert("part_index".into(), TypedValue::Int(index as i64));
        values.insert("basis".into(), TypedValue::Blob(bytes.to_vec()));
        row_store
            .insert("corpus_provider_basis", values)
            .map(|_| ())
            .map_err(|e| store_unavailable(step, e))
    };
    if row.basis.is_empty() {
        return insert_part(0, &[], "basis write parts insert empty");
    }
    for (index, chunk) in row.basis.chunks(chunk_byte_limit).enumerate() {
        insert_part(index, chunk, "basis write parts insert")?;
    }
    Ok(())
}
