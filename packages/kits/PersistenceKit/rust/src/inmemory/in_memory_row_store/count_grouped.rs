use super::InMemoryRowStore;
use crate::error::{validate_group_column, validate_text_predicate_columns, StorageError, StorageResult};
use crate::predicate::StoragePredicate;
use crate::types::TypedValue;
use crate::{GroupKey, RowGroupCount};
use std::collections::BTreeMap;

impl InMemoryRowStore {
    pub(super) fn count_grouped_impl(
        &self,
        table: &str,
        group_by: &GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<RowGroupCount>> {
        let state = self.state.lock().map_err(|_| StorageError::BackendError {
            underlying: "count_grouped: in-memory state lock poisoned".to_string(),
        })?;
        let t = state.tables.get(table);
        validate_group_column(table, group_by, t.map(|t| &t.declaration))?;
        validate_text_predicate_columns(table, predicate, |c| t?.declaration.declared_column_type(c))?;
        let column = group_by.column();
        let groups = t.into_iter().flat_map(|t| self.select(t, predicate)).fold(
            BTreeMap::<Option<String>, usize>::new(),
            |mut groups, (_, row)| {
                let key = match (row.get(column), group_by) {
                    (Some(TypedValue::Text(text)), GroupKey::Column(_)) => Some(text.clone()),
                    (Some(TypedValue::Text(text)), GroupKey::AsciiLowercased(_)) => {
                        Some(text.to_ascii_lowercase())
                    }
                    _ => None,
                };
                *groups.entry(key).or_default() += 1;
                groups
            },
        );
        Ok(groups
            .into_iter()
            .map(|(key, count)| RowGroupCount { key, count })
            .collect())
    }
}
