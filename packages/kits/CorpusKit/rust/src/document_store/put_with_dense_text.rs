// put_with_dense_text.rs: `CorpusDocumentStore::put_with_dense_text`, the canonical insert or revision-bumping update.

use super::{CorpusDocumentStore, CHANGE_KIND_UPSERT};
use crate::content::{content_digest, CorpusContentRecord, CorpusContentSource};
use crate::error::CorpusKitError;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;

impl CorpusDocumentStore {
    /// Insert or update canonical content with an optional dense-composition
    /// text for the float vector lane. The `dense_composition_text` is stored
    /// in `corpus_documents.dense_text` (NULL when None) and returned in every
    /// subsequent `record()` call so the engine can recompose the dense vector
    /// on any retrain or reindex without external input.
    ///
    /// Idempotence: if BOTH `text` AND `dense_composition_text` are unchanged
    /// from the persisted row, the call is a no-op (same record, no revision
    /// bump, no journal entry). A change to either bumps the revision.
    pub fn put_with_dense_text(
        &self,
        text: &str,
        dense_composition_text: Option<&str>,
        id: &str,
        now_millis: i64,
    ) -> Result<CorpusContentRecord, CorpusKitError> {
        let digest = content_digest(text);
        if let Some(existing) = self.record(id)? {
            // Idempotence anchor: both lexical text (same digest) AND dense text
            // must match for a no-op. A changed dense text without a changed lexical
            // text still bumps the revision — the dense vector must be recomposed
            // and the coverage row invalidated.
            if existing.digest == digest
                && existing.dense_composition_text.as_deref() == dense_composition_text
            {
                return Ok(existing);
            }
            let bumped = CorpusContentRecord {
                id: id.to_string(),
                revision: existing.revision + 1,
                digest: digest.clone(),
                text: text.to_string(),
                // A changed-text re-put keeps the record's first filed date:
                // only `updated_at` moves (the write about to be made).
                filed_at_millis: existing.filed_at_millis,
                dense_composition_text: dense_composition_text.map(|s| s.to_string()),
                ssc_facts: None, // supplied by the GLK layer
            };
            let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
            values.insert("revision".into(), TypedValue::Int(bumped.revision));
            values.insert("digest".into(), TypedValue::Text(digest.clone()));
            values.insert("text".into(), TypedValue::Text(text.to_string()));
            values.insert(
                "dense_text".into(),
                match dense_composition_text {
                    Some(d) => TypedValue::Text(d.to_string()),
                    None => TypedValue::Null,
                },
            );
            values.insert("updated_at".into(), TypedValue::Timestamp(now_millis));
            self.storage
                .row_store()
                .update(
                    "corpus_documents",
                    values,
                    &StoragePredicate::Eq(
                        Column::new("corpus_documents", "content_id"),
                        TypedValue::Text(id.to_string()),
                    ),
                )
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
            self.journal(CHANGE_KIND_UPSERT, id, bumped.revision, Some(&digest), now_millis)?;
            return Ok(bumped);
        }
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("content_id".into(), TypedValue::Text(id.to_string()));
        values.insert("revision".into(), TypedValue::Int(1));
        values.insert("digest".into(), TypedValue::Text(digest.clone()));
        values.insert("text".into(), TypedValue::Text(text.to_string()));
        values.insert(
            "dense_text".into(),
            match dense_composition_text {
                Some(d) => TypedValue::Text(d.to_string()),
                None => TypedValue::Null,
            },
        );
        values.insert("created_at".into(), TypedValue::Timestamp(now_millis));
        values.insert("updated_at".into(), TypedValue::Timestamp(now_millis));
        self.storage
            .row_store()
            .insert("corpus_documents", values)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        self.journal(CHANGE_KIND_UPSERT, id, 1, Some(&digest), now_millis)?;
        // Answer with the stored capture time: durable backends may clamp the
        // timestamp, while InMemory keeps the caller's raw milliseconds.
        self.record(id)?.ok_or_else(|| {
            CorpusKitError::StoreUnavailable(format!("inserted document {id} could not be read back"))
        })
    }
}
