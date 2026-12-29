use std::collections::HashMap;

use persistence_kit::{Column, OrderClause, RowStore, StorageError, StoragePredicate, StorageResult, TypedValue};

use super::InvertedIndexStore;
use crate::engine::bm25_weighting::{BM25Parameters, BM25Weighting, TermFreqTable};
use crate::engine::inverted_index::InvertedIndex;

const LOAD_PAGE_ROWS: usize = 50_000;

impl InvertedIndexStore {

    pub(super) fn walk_pages(
        rows: &dyn RowStore,
        after_page: &mut dyn FnMut() -> bool,
        table: &str,
        key: &[&str],
        columns: &[&str],
        mut visit: impl FnMut(&persistence_kit::StorageRow),
    ) -> StorageResult<bool> {
        let key_columns: Vec<Column> = key.iter().map(|k| Column::new(table, *k)).collect();
        let order: Vec<OrderClause> = key_columns.iter().cloned().map(OrderClause::ascending).collect();
        let mut after: Option<Vec<TypedValue>> = None;
        loop {
            let predicate = after.as_ref().map(|last| {
                let mut alternatives = Vec::with_capacity(key_columns.len());
                for (n, column) in key_columns.iter().enumerate() {
                    let mut all: Vec<StoragePredicate> = key_columns[..n]
                        .iter()
                        .zip(last)
                        .map(|(c, v)| StoragePredicate::Eq(c.clone(), v.clone()))
                        .collect();
                    all.push(StoragePredicate::Gt(column.clone(), last[n].clone()));
                    alternatives.push(StoragePredicate::And(all));
                }
                StoragePredicate::Or(alternatives)
            });
            let page = rows.query_projected(table, columns, predicate.as_ref(), &order, Some(LOAD_PAGE_ROWS), None)?;
            if !after_page() { return Ok(false); }
            let full = page.len() == LOAD_PAGE_ROWS;
            for row in &page {
                let last: Option<Vec<TypedValue>> = key.iter().map(|k| row.get(k).cloned()).collect();
                if let Some(last) = last {
                    after = Some(last);
                }
                visit(row);
            }
            if !full {
                return Ok(true);
            }
        }
    }

    pub(super) fn load_state(
        rows: &dyn RowStore, after_page: &mut dyn FnMut() -> bool,
    ) -> StorageResult<Option<(TermFreqTable, HashMap<String, usize>)>> {
        let mut term_freqs = TermFreqTable::new();
        let complete = Self::walk_pages(
            rows, after_page, "iix_termfreqs", &["term", "item_id"], &["term", "item_id", "freq"], |row| {
                if let (Some(TypedValue::Text(t)), Some(TypedValue::Text(i)), Some(TypedValue::Int(f))) =
                    (row.get("term"), row.get("item_id"), row.get("freq"))
                {
                    term_freqs.entry(t.clone()).or_default().insert(i.clone(), *f as usize);
                }
            },
        )?;
        if !complete { return Ok(None); }
        let mut doc_lengths = HashMap::new();
        let complete = Self::walk_pages(
            rows, after_page, "iix_doclens", &["item_id"], &["item_id", "length"], |row| {
                if let (Some(TypedValue::Text(i)), Some(TypedValue::Int(l))) = (row.get("item_id"), row.get("length")) {
                    doc_lengths.insert(i.clone(), *l as usize);
                }
            },
        )?;
        Ok(complete.then_some((term_freqs, doc_lengths)))
    }

    pub(super) fn load_tables(&self) -> StorageResult<(TermFreqTable, HashMap<String, usize>)> {
        Self::load_state(self.storage.row_store().as_ref(), &mut || true)?
            .ok_or_else(|| StorageError::BackendError { underlying: "interrupted keyword load".into() })
    }

    pub fn build_index(&self, parameters: BM25Parameters) -> StorageResult<(InvertedIndex, HashMap<String, u32>)> {
        let (term_freqs, doc_lengths) = self.load_tables()?;
        Ok(BM25Weighting::build(&term_freqs, &doc_lengths, parameters))
    }
}
