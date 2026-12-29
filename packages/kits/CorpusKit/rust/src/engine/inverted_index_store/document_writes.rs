use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::Ordering;

use persistence_kit::{Column, IsolationLevel, RowStore, StoragePredicate, StorageResult, TypedValue};

use super::InvertedIndexStore;
use crate::KeywordPostingsChange;

const MAX_SET_ASIDE: usize = 8;

impl InvertedIndexStore {
    pub fn index(&self, item_id: &str, tokens: &[String]) -> StorageResult<()> {
        let mut changes = Vec::with_capacity(1);
        self.begin_writes();
        let outcome = self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            changes.clear();
            changes.push(self.index_into(item_id, tokens, txn.row_store().as_ref())?);
            Ok(())
        });
        self.finish_document_transaction(outcome, &changes)
    }

    pub fn index_into(
        &self, item_id: &str, tokens: &[String], rows: &dyn RowStore,
    ) -> StorageResult<KeywordPostingsChange> {
        let prior_terms = self.prior_terms(rows, item_id)?;
        let prior_length = Self::prior_length(rows, item_id)?;
        Self::delete_rows(rows, item_id)?;
        let mut term_frequencies = HashMap::new();
        for token in tokens {
            *term_frequencies.entry(token.clone()).or_insert(0usize) += 1;
        }
        for (term, &freq) in &term_frequencies {
            let mut values = BTreeMap::new();
            values.insert("term".to_string(), TypedValue::Text(term.clone()));
            values.insert("item_id".to_string(), TypedValue::Text(item_id.to_string()));
            values.insert("freq".to_string(), TypedValue::Int(freq as i64));
            rows.insert("iix_termfreqs", values)?;
        }
        if !tokens.is_empty() {
            let mut values = BTreeMap::new();
            values.insert("item_id".to_string(), TypedValue::Text(item_id.to_string()));
            values.insert("length".to_string(), TypedValue::Int(tokens.len() as i64));
            rows.insert("iix_doclens", values)?;
        }
        let mut change = KeywordPostingsChange::new(item_id.to_owned(), term_frequencies, tokens.len(), prior_terms);
        change.counts_delta = Some(Self::counts_delta(
            rows, &change, prior_length, &Default::default(), &Default::default(),
        )?);
        Ok(change)
    }

    pub fn index_batch(&self, items: &[(&str, &[String])]) -> StorageResult<Vec<String>> {
        let mut failed: Vec<String> = Vec::new();
        let mut previous_failed_first = false;
        let mut changes = Vec::with_capacity(items.len());
        loop {
            let mut newly_failed = None;
            self.begin_writes();
            let outcome = self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                changes.clear();
                newly_failed = None;
                let rows = txn.row_store();
                for (item_id, tokens) in items {
                    if failed.iter().any(|f| f == item_id) {
                        continue;
                    }
                    let change = self.index_into(item_id, tokens, rows.as_ref()).inspect_err(|_| {
                        newly_failed = Some(item_id.to_string());
                    })?;
                    changes.push(change);
                }
                Ok(())
            });
            match self.finish_document_transaction(outcome, &changes) {
                Ok(()) => return Ok(failed),
                Err(error) => {
                    let Some(item_id) = newly_failed else { return Err(error) };
                    if (changes.is_empty() && previous_failed_first) || failed.len() >= MAX_SET_ASIDE {
                        return Err(error);
                    }
                    previous_failed_first = changes.is_empty();
                    failed.push(item_id);
                }
            }
        }
    }

    fn finish_document_transaction(
        &self, outcome: StorageResult<()>, changes: &[KeywordPostingsChange],
    ) -> StorageResult<()> {
        if outcome.is_ok() {
            self.commit_writes(changes);
            self.durable_commits.fetch_add(1, Ordering::Relaxed);
        } else {
            self.abandon_writes();
        }
        outcome
    }

    pub fn remove(&self, item_id: &str) -> StorageResult<()> {
        self.index(item_id, &[])
    }

    pub(super) fn prior_terms(&self, rows: &dyn RowStore, item_id: &str) -> StorageResult<Option<Vec<String>>> {
        let predicate = StoragePredicate::Eq(
            Column::new("iix_termfreqs", "item_id"), TypedValue::Text(item_id.to_string()),
        );
        let prior = rows.query_projected("iix_termfreqs", &["term"], Some(&predicate), &[], None, None)?;
        Ok(Some(prior.iter().filter_map(|row| match row.get("term") {
            Some(TypedValue::Text(term)) => Some(term.clone()),
            _ => None,
        }).collect()))
    }

    fn delete_rows(rows: &dyn RowStore, item_id: &str) -> StorageResult<()> {
        for table in ["iix_termfreqs", "iix_doclens"] {
            rows.delete(
                table,
                &StoragePredicate::Eq(
                    Column::new(table, "item_id"),
                    TypedValue::Text(item_id.to_string()),
                ),
            )?;
        }
        Ok(())
    }
}
