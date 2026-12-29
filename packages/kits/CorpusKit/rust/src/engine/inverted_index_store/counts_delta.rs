use super::InvertedIndexStore;
use crate::engine::KeywordCorpusCounts;
use crate::KeywordPostingsChange;
use persistence_kit::{Column, RowStore, StoragePredicate, StorageResult, TypedValue};
use std::collections::{HashMap, HashSet};

impl InvertedIndexStore {
    pub(super) fn prior_length(rows: &dyn RowStore, id: &str) -> StorageResult<Option<i64>> {
        let predicate = StoragePredicate::Eq(Column::new("iix_doclens", "item_id"), TypedValue::Text(id.to_owned()));
        let prior = rows.query_projected("iix_doclens", &["length"], Some(&predicate), &[], Some(1), None)?;
        Ok(match prior.first().and_then(|row| row.get("length")) {
            Some(TypedValue::Int(length)) => Some(*length),
            _ => None,
        })
    }

    pub(super) fn counts_delta(rows: &dyn RowStore, change: &KeywordPostingsChange,
        prior_length: Option<i64>, added: &HashSet<String>, removed: &HashMap<String, Vec<TypedValue>>,
    ) -> StorageResult<KeywordCorpusCounts> {
        let prior: HashSet<_> = change.prior_terms.iter().flatten().collect();
        let next: HashSet<_> = change.term_frequencies.keys().collect();
        let mut distinct_terms = 0;
        for &term in prior.symmetric_difference(&next) {
            if added.contains(term) { continue; }
            let item = Column::new("iix_termfreqs", "item_id");
            let id = TypedValue::Text(change.item_id.clone());
            let others = match removed.get(term) {
                Some(ids) => {
                    let mut excluded = ids.clone();
                    excluded.push(id);
                    StoragePredicate::Not(Box::new(StoragePredicate::In(item, excluded)))
                }
                None => StoragePredicate::Neq(item, id),
            };
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("iix_termfreqs", "term"), TypedValue::Text(term.clone())),
                others,
            ]);
            if rows.query_projected("iix_termfreqs", &["item_id"], Some(&predicate), &[], Some(1), None)?.is_empty() {
                distinct_terms += if next.contains(term) { 1 } else { -1 };
            }
        }
        Ok(KeywordCorpusCounts {
            documents: i64::from(!next.is_empty()) - i64::from(prior_length.is_some()),
            total_length: i64::try_from(change.length).unwrap_or(i64::MAX) - prior_length.unwrap_or(0),
            postings: i64::try_from(next.len()).unwrap_or(i64::MAX) - i64::try_from(prior.len()).unwrap_or(i64::MAX),
            distinct_terms,
        })
    }
}
