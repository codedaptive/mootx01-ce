// corpus_content_source.rs: `CorpusDocumentStore`'s `CorpusContentSource` impl and its filed-date decoder; one trait impl of 201 lines, which cannot be split across files without new delegating functions, so it stays whole under the small-files conversion's no-logic-change rule.

use super::{CorpusDocumentStore, CHANGE_KIND_REMOVE, CHANGE_KIND_UPSERT};
use crate::content::{
    CorpusContentChange, CorpusContentChangeBatch, CorpusContentId, CorpusContentRecord,
    CorpusContentSource,
};
use crate::error::CorpusKitError;
use persistence_kit::{Column, OrderClause, OrderDirection, StoragePredicate, StorageRow, TypedValue};
use std::collections::HashMap;

/// The record's filed date: the row's `created_at`, written once by the first put
/// of the content ID and never rewritten by a changed-text re-put. `None` when the
/// row carries no timestamp there (a malformed row, skipped like any other
/// undecodable one).
fn filed_at_of(row: &StorageRow) -> Option<i64> {
    match row.get("created_at") {
        Some(TypedValue::Timestamp(millis)) => Some(*millis),
        _ => None,
    }
}

impl CorpusContentSource for CorpusDocumentStore {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                "corpus_documents",
                Some(&StoragePredicate::Eq(
                    Column::new("corpus_documents", "content_id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let (Some(TypedValue::Int(revision)), Some(TypedValue::Text(digest)), Some(TypedValue::Text(text))) =
            (row.get("revision"), row.get("digest"), row.get("text"))
        else {
            return Ok(None);
        };
        let Some(filed_at_millis) = filed_at_of(row) else {
            return Ok(None);
        };
        // dense_text is NULL when not set (existing rows and all puts that did not
        // supply a dense-composition text). None → effective_dense_text() falls back
        // to text, preserving identical behavior for existing callers.
        let dense_composition_text = match row.get("dense_text") {
            Some(TypedValue::Text(dt)) => Some(dt.clone()),
            _ => None,
        };
        Ok(Some(CorpusContentRecord {
            id: id.to_string(),
            revision: *revision,
            digest: digest.clone(),
            text: text.clone(),
            filed_at_millis,
            dense_composition_text,
            // ssc_facts is not stored in corpus_documents; it is supplied by the
            // GLK layer (drawers.ssc_facts) when building a record for
            // index composition. The document store returns None here.
            ssc_facts: None,
        }))
    }

    /// Optimized batch fetch using WHERE…IN queries of at most
    /// `IN_LIST_CHUNK_SIZE` ids each. Overrides the trait default (N serial reads) for the standalone store path.
    fn records_for(
        &self,
        ids: &[&str],
    ) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        // Distinct ids: `query_in_chunks` requires them.
        let mut seen = std::collections::HashSet::new();
        let values: Vec<TypedValue> = ids
            .iter()
            .filter(|id| seen.insert(**id))
            .map(|id| TypedValue::Text(id.to_string()))
            .collect();
        let rows = persistence_kit::query_in_chunks(
            &*self.storage.row_store(),
            "corpus_documents",
            &Column::new("corpus_documents", "content_id"),
            &values,
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut result = HashMap::new();
        for row in &rows {
            let (
                Some(TypedValue::Text(content_id)),
                Some(TypedValue::Int(revision)),
                Some(TypedValue::Text(digest)),
                Some(TypedValue::Text(text)),
            ) = (
                row.get("content_id"),
                row.get("revision"),
                row.get("digest"),
                row.get("text"),
            )
            else {
                continue;
            };
            let Some(filed_at_millis) = filed_at_of(row) else {
                continue;
            };
            let dense_composition_text = match row.get("dense_text") {
                Some(TypedValue::Text(dt)) => Some(dt.clone()),
                _ => None,
            };
            result.insert(
                content_id.clone(),
                CorpusContentRecord {
                    id: content_id.clone(),
                    revision: *revision,
                    digest: digest.clone(),
                    text: text.clone(),
                    filed_at_millis,
                    dense_composition_text,
                    ssc_facts: None, // supplied by the GLK layer
                },
            );
        }
        Ok(result)
    }

    fn changes(
        &self,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        if limit == 0 {
            return Ok(CorpusContentChangeBatch::empty());
        }
        let after: i64 = match cursor {
            Some(c) => c.parse().map_err(|_| {
                CorpusKitError::DecodingFailure(format!(
                    "corpus content cursor is not a journal sequence: {c}"
                ))
            })?,
            None => 0,
        };
        let rows = self
            .storage
            .row_store()
            .query(
                "corpus_content_changes",
                Some(&StoragePredicate::Gt(
                    Column::new("corpus_content_changes", "seq"),
                    TypedValue::Int(after),
                )),
                &[OrderClause {
                    column: Column::new("corpus_content_changes", "seq"),
                    direction: OrderDirection::Ascending,
                }],
                Some(limit),
                None,
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut changes = Vec::with_capacity(rows.len());
        let mut last_seq = after;
        for row in &rows {
            let (Some(TypedValue::Int(seq)), Some(TypedValue::Text(content_id)), Some(TypedValue::Int(revision)), Some(TypedValue::Int(kind))) =
                (row.get("seq"), row.get("content_id"), row.get("revision"), row.get("kind"))
            else {
                continue;
            };
            last_seq = *seq;
            match *kind {
                CHANGE_KIND_UPSERT => {
                    let Some(TypedValue::Text(digest)) = row.get("digest") else {
                        continue;
                    };
                    changes.push(CorpusContentChange::Upsert {
                        id: content_id.clone(),
                        revision: *revision,
                        digest: digest.clone(),
                    });
                }
                CHANGE_KIND_REMOVE => {
                    changes.push(CorpusContentChange::Remove {
                        id: content_id.clone(),
                        revision: *revision,
                    });
                }
                _ => continue,
            }
        }
        let next_cursor = if changes.is_empty() {
            None
        } else {
            Some(last_seq.to_string())
        };
        Ok(CorpusContentChangeBatch {
            changes,
            next_cursor,
        })
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let rows = self
            .storage
            .row_store()
            .query("corpus_documents", None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut out: Vec<String> = rows
            .iter()
            .filter_map(|row| match row.get("content_id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            })
            .collect();
        out.sort();
        Ok(out)
    }
}
