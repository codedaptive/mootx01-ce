//! `DatasetStore` for `InMemoryDatasetStore`. Over 150 lines on purpose: one trait impl block, which cannot be split across files.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;
use super::{InMemoryDatasetStore, InMemoryDatasetTable};
use crate::dataset_store::evaluate_predicate::inmemory_evaluate_predicate;
use crate::dataset_store::{
    dataset_sort_cmp, dataset_table_name, ColumnStats, DatasetIndexDeclaration, DatasetSchema, DatasetStore,
};
use crate::error::{
    validate_projected_columns, validate_sql_identifier, validate_text_predicate_columns, StorageError, StorageResult,
};
use crate::predicate::{OrderClause, OrderDirection, StoragePredicate};
use crate::types::{StorageRow, TypedValue};

impl DatasetStore for InMemoryDatasetStore {
    fn create_dataset(
        &self,
        id: Uuid,
        schema: &DatasetSchema,
        indexes: &[DatasetIndexDeclaration],
    ) -> StorageResult<()> {
        // Validate all user-supplied column names.
        for col in &schema.columns {
            validate_sql_identifier(&col.name)?;
        }
        for idx in indexes {
            validate_sql_identifier(&idx.column)?;
        }

        let table_name = dataset_table_name(id);
        let mut guard = self.state.lock().unwrap();

        // Idempotent: no-op if the table already exists (CREATE IF NOT EXISTS
        // semantics), so the first create's column declaration wins.
        guard.tables.entry(table_name).or_insert_with(|| InMemoryDatasetTable {
            pk_column: schema.primary_key_column.clone(),
            declared_columns: schema.columns.iter().map(|c| c.name.clone()).collect(),
            column_types: schema.columns.iter().map(|c| (c.name.clone(), c.column_type)).collect(),
            rows: BTreeMap::new(),
            next_key: 0,
        });
        Ok(())
    }

    fn append_rows(
        &self,
        id: Uuid,
        rows: &[BTreeMap<String, TypedValue>],
    ) -> StorageResult<()> {
        if rows.is_empty() {
            return Ok(());
        }

        // Validate column names from the first row.
        if let Some(first) = rows.first() {
            for key in first.keys() {
                validate_sql_identifier(key)?;
            }
        }

        let table_name = dataset_table_name(id);
        let mut guard = self.state.lock().unwrap();
        let table = guard.tables.get_mut(&table_name).ok_or_else(|| {
            StorageError::InvalidQuery {
                detail: format!(
                    "append_rows: dataset {table_name} not found — call create_dataset first"
                ),
            }
        })?;

        // Pre-sort ascending by PK when declared.
        let mut sorted_rows: Vec<BTreeMap<String, TypedValue>> = rows.to_vec();
        let pk = table.pk_column.clone();
        if let Some(ref pk_col) = pk {
            sorted_rows.sort_by(|a, b| {
                dataset_sort_cmp(
                    a.get(pk_col).unwrap_or(&TypedValue::Null),
                    b.get(pk_col).unwrap_or(&TypedValue::Null),
                )
            });
        }

        for row in sorted_rows {
            let key = table.next_key;
            table.next_key += 1;
            table.rows.insert(key, row);
        }
        Ok(())
    }

    fn query_rows(
        &self,
        id: Uuid,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        columns: Option<&[String]>,
    ) -> StorageResult<Vec<StorageRow>> {
        let table_name = dataset_table_name(id);

        let guard = self.state.lock().unwrap();
        let table = guard.tables.get(&table_name);
        if let Some(cols) = columns {
            validate_projected_columns(&table_name, cols, table.map(|t| &t.declared_columns))?;
        }
        validate_text_predicate_columns(&table_name, predicate, |c| table?.column_types.get(c).copied())?;
        let table = table.ok_or_else(|| StorageError::InvalidQuery {
            detail: format!("query_rows: dataset {table_name} not found"),
        })?;
        let projected: Option<HashSet<&str>> = columns.map(|cols| {
            cols.iter().map(|s| s.as_str()).collect()
        });

        // Filter rows by predicate (order-stable: BTreeMap iterates by key).
        let mut matched: Vec<BTreeMap<String, TypedValue>> = table
            .rows
            .values()
            .filter(|row| {
                if let Some(pred) = predicate {
                    inmemory_evaluate_predicate(pred, row)
                } else {
                    true
                }
            })
            .cloned()
            .collect();

        // Apply ordering before projection (ORDER BY can reference non-projected cols).
        if !order_by.is_empty() {
            matched.sort_by(|lhs, rhs| {
                for clause in order_by {
                    let lv = lhs.get(&clause.column.name).unwrap_or(&TypedValue::Null);
                    let rv = rhs.get(&clause.column.name).unwrap_or(&TypedValue::Null);
                    // The dataset sort order (I-26).
                    let cmp = dataset_sort_cmp(lv, rv);
                    if cmp != std::cmp::Ordering::Equal {
                        return if clause.direction == OrderDirection::Ascending {
                            cmp
                        } else {
                            cmp.reverse()
                        };
                    }
                }
                std::cmp::Ordering::Equal
            });
        }

        // Pagination.
        if let Some(off) = offset {
            if off > 0 {
                matched = matched.into_iter().skip(off).collect();
            }
        }
        if let Some(lim) = limit {
            matched.truncate(lim);
        }

        // Apply projection last: keep exactly the named keys of each row (every
        // named column is declared, checked above).
        let result = matched
            .into_iter()
            .map(|row| {
                if let Some(ref cols) = projected {
                    if !cols.is_empty() {
                        return StorageRow::new(
                            row.into_iter()
                                .filter(|(k, _)| cols.contains(k.as_str()))
                                .collect(),
                        );
                    }
                }
                StorageRow::new(row)
            })
            .collect();

        Ok(result)
    }

    fn column_stats(&self, id: Uuid, column: &str) -> StorageResult<ColumnStats> {
        validate_sql_identifier(column)?;
        let table_name = dataset_table_name(id);
        let guard = self.state.lock().unwrap();
        let table = guard.tables.get(&table_name).ok_or_else(|| {
            StorageError::InvalidQuery {
                detail: format!("column_stats: dataset {table_name} not found"),
            }
        })?;

        let mut count: i64 = 0;
        let mut null_count: i64 = 0;
        let mut seen: HashSet<TypedValue> = HashSet::new();
        let mut min_val: TypedValue = TypedValue::Null;
        let mut max_val: TypedValue = TypedValue::Null;

        for row in table.rows.values() {
            let v = row.get(column).unwrap_or(&TypedValue::Null);
            match v {
                TypedValue::Null => {
                    null_count += 1;
                }
                non_null => {
                    count += 1;
                    seen.insert(non_null.clone());
                    // Update min — smaller values sort before current min.
                    if matches!(min_val, TypedValue::Null)
                        || dataset_sort_cmp(non_null, &min_val) == Ordering::Less
                    {
                        min_val = non_null.clone();
                    }
                    // Update max — larger values sort after current max.
                    if matches!(max_val, TypedValue::Null)
                        || dataset_sort_cmp(&max_val, non_null) == Ordering::Less
                    {
                        max_val = non_null.clone();
                    }
                }
            }
        }

        Ok(ColumnStats {
            count,
            distinct_count: seen.len() as i64,
            null_count,
            min: min_val,
            max: max_val,
        })
    }

    fn drop_dataset(&self, id: Uuid) -> StorageResult<()> {
        let table_name = dataset_table_name(id);
        let mut guard = self.state.lock().unwrap();
        guard.tables.remove(&table_name);
        Ok(())
    }
}
