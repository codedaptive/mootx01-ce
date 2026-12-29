// journal.rs: `CorpusDocumentStore::journal`, the append of one `corpus_content_changes` row.

use super::CorpusDocumentStore;
use crate::error::CorpusKitError;
use persistence_kit::{Column, OrderClause, OrderDirection, TypedValue};
use std::collections::BTreeMap;

impl CorpusDocumentStore {
    pub(super) fn journal(
        &self,
        kind: i64,
        id: &str,
        revision: i64,
        digest: Option<&str>,
        now_millis: i64,
    ) -> Result<(), CorpusKitError> {
        let mut guard = self
            .next_seq
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("document store mutex poisoned".into()))?;
        let seq = match *guard {
            Some(next) => next,
            None => {
                let rows = self
                    .storage
                    .row_store()
                    .query(
                        "corpus_content_changes",
                        None,
                        &[OrderClause {
                            column: Column::new("corpus_content_changes", "seq"),
                            direction: OrderDirection::Descending,
                        }],
                        Some(1),
                        None,
                    )
                    .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
                match rows.first().and_then(|r| r.get("seq")) {
                    Some(TypedValue::Int(max_seq)) => max_seq + 1,
                    _ => 1,
                }
            }
        };
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("seq".into(), TypedValue::Int(seq));
        values.insert("content_id".into(), TypedValue::Text(id.to_string()));
        values.insert("revision".into(), TypedValue::Int(revision));
        values.insert(
            "digest".into(),
            match digest {
                Some(d) => TypedValue::Text(d.to_string()),
                None => TypedValue::Null,
            },
        );
        values.insert("kind".into(), TypedValue::Int(kind));
        values.insert("changed_at".into(), TypedValue::Timestamp(now_millis));
        self.storage
            .row_store()
            .insert("corpus_content_changes", values)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        *guard = Some(seq + 1);
        Ok(())
    }
}
