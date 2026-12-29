//! InMemoryRowStore: the in-memory row store and its predicate row selection.

use super::evaluate_predicate::evaluate_predicate;
use super::state::State;
use super::stored_row_key::StoredRowKey;
use super::table::Table;
use crate::dataset_store::dataset_sort_cmp;
use crate::error::{validate_text_predicate_columns, StorageError, StorageResult};
use crate::observer::ObserverHub;
use crate::predicate::{OrderClause, OrderDirection, StoragePredicate};
use crate::tx_coordinator::TxCoordinator;
use crate::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[cfg(test)]
use std::sync::atomic::AtomicUsize;

mod count_grouped;
mod delete_impl;
mod insert_impl;
mod key_resolution;
mod row_store_impl;
mod upsert_impl;

// ----- RowStore -----

pub(super) struct InMemoryRowStore {
    pub(super) state: Arc<Mutex<State>>,
    pub(super) hub: Arc<ObserverHub>,
    /// Shared transaction owner: writes take a `WriteTurn` (see `InMemoryStorage::tx_coord`).
    pub(super) tx_coord: Arc<TxCoordinator>,
    /// Test seam shared with `InMemoryStorage::rows_evaluated`.
    #[cfg(test)]
    pub(super) rows_evaluated: Arc<AtomicUsize>,
}

impl InMemoryRowStore {
    /// Count one evaluation on the test seam. Every row a predicate or the
    /// upsert conflict check is evaluated on passes through here, on the index
    /// path and the scan alike.
    fn count_evaluation(&self) {
        #[cfg(test)]
        self.rows_evaluated.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Evaluate `predicate` on `row`, counted on the test seam.
    fn evaluates(&self, predicate: &StoragePredicate, row: &BTreeMap<String, TypedValue>) -> bool {
        self.count_evaluation();
        evaluate_predicate(predicate, row)
    }

    /// The full-row query over `state`, which the caller holds locked: the
    /// rows of `table` matching `predicate`, sorted by `order_by` under the
    /// dataset sort order, then offset and limit. `query` and
    /// `query_projected` share it, so a projected read checks the declaration
    /// and reads the rows under the same lock hold.
    fn query_in(
        &self,
        state: &State,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        validate_text_predicate_columns(table, predicate, |c| state.tables.get(table)?.declaration.declared_column_type(c))?;
        let t = state
            .tables
            .get(table)
            .ok_or_else(|| StorageError::InvalidQuery {
                detail: format!("query: table {} not found", table),
            })?;
        // Index path or scan (see `select`): the scan's order either way, so
        // the stable sort below breaks ORDER BY ties identically.
        let mut results: Vec<StorageRow> = self
            .select(t, predicate)
            .into_iter()
            .map(|(_, row)| StorageRow::new(row.clone()))
            .collect();
        if !order_by.is_empty() {
            results.sort_by(|a, b| {
                for clause in order_by {
                    let lv = a
                        .get(&clause.column.name)
                        .cloned()
                        .unwrap_or(TypedValue::Null);
                    let rv = b
                        .get(&clause.column.name)
                        .cloned()
                        .unwrap_or(TypedValue::Null);
                    // ORDER BY uses the dataset sort order (SPEC I-26, B-4), the one
                    // total order shared with the dataset stores. A comparator that
                    // is not total (NaN under `partial_cmp`, mixed types as None)
                    // can make `sort_by` panic. Predicates keep
                    // `compare_typed_values` (SQL semantics).
                    let order = dataset_sort_cmp(&lv, &rv);
                    if order != std::cmp::Ordering::Equal {
                        return match clause.direction {
                            OrderDirection::Ascending => order,
                            OrderDirection::Descending => order.reverse(),
                        };
                    }
                }
                std::cmp::Ordering::Equal
            });
        }
        if let Some(o) = offset {
            results = results.into_iter().skip(o).collect();
        }
        if let Some(l) = limit {
            results.truncate(l);
        }
        Ok(results)
    }

    /// The rows of `table` matching `predicate` (every row when it is
    /// `None`), in `StoredRowKey` order: the one row selection `query`,
    /// `count`, `update` and `delete` share.
    ///
    /// A predicate the column index answers (see `ColumnIndex::candidates`)
    /// evaluates the full predicate on its candidates only; any other
    /// predicate is evaluated on every row. The candidates are a superset of
    /// the matches and come in `StoredRowKey` order, the order of the scan,
    /// so both paths return the same rows in the same order.
    fn select<'t>(
        &self,
        table: &'t Table,
        predicate: Option<&StoragePredicate>,
    ) -> Vec<(&'t StoredRowKey, &'t BTreeMap<String, TypedValue>)> {
        let Some(predicate) = predicate else {
            return table.rows.iter().collect();
        };
        match table.column_index.candidates(predicate) {
            Some(candidates) => candidates
                .iter()
                .filter_map(|k| table.rows.get_key_value(k))
                .filter(|(_, row)| self.evaluates(predicate, row))
                .collect(),
            None => table.rows.iter().filter(|(_, row)| self.evaluates(predicate, row)).collect(),
        }
    }
}
