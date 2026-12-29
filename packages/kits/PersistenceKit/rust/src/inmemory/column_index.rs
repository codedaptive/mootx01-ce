//! ColumnIndex: the per-column equality index over a table's indexed columns.

use super::stored_row_key::StoredRowKey;
use crate::predicate::StoragePredicate;
use crate::types::TypedValue;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// Per-column equality index over a table's indexed columns (primary key,
/// unique constraints, declared indexes), so a query, count, update or delete
/// by one of them, and the upsert conflict lookup, reach the matching rows
/// without evaluating every row. Each column of a composite key or index is
/// indexed on its own (a lookup by the second column of `(term, item_id)`
/// needs that column's index).
///
/// `by_column` maps column name -> normalised value text -> the
/// `StoredRowKey`s of the rows holding that value. Only `Text` and `Uuid`
/// values are indexed (see [`key_text`]); a row whose indexed column holds
/// anything else, or nothing, has no entry for that column and is reachable
/// only by a scan. `columns` is the set `by_column` was built for.
#[derive(Clone, Default)]
pub(super) struct ColumnIndex {
    pub(super) columns: BTreeSet<String>,
    by_column: BTreeMap<String, BTreeMap<String, BTreeSet<StoredRowKey>>>,
}

/// The index key for a value: the text the SQLite backend stores for it. A
/// `Text` is its string as written, a `Uuid` its uppercase hyphenated text.
/// This is the equivalence `stored_eq` applies to a `Text`/`Uuid` pair (and to
/// two `Text`s, by bytes), so a value and a row value are `stored_eq` exactly
/// when their index keys are equal. Any other variant is not indexed, so an
/// `Eq` or `In` naming one scans rather than consults the index. That covers
/// `Null`: under SQLite three-valued logic a NULL operand is UNKNOWN against
/// every row, so its scan finds nothing, and a NULL `In` member contributes
/// no matches of its own.
fn key_text(value: &TypedValue) -> Option<Cow<'_, str>> {
    match value {
        TypedValue::Text(s) => Some(Cow::Borrowed(s.as_str())),
        TypedValue::Uuid(u) => Some(Cow::Owned(u.to_string().to_uppercase())),
        _ => None,
    }
}

impl ColumnIndex {
    /// Record `row`, held under `key`, under each indexed column it has an
    /// indexable value for.
    pub(super) fn add(&mut self, key: &StoredRowKey, row: &BTreeMap<String, TypedValue>) {
        for column in &self.columns {
            if let Some(text) = row.get(column).and_then(key_text) {
                self.by_column
                    .entry(column.clone())
                    .or_default()
                    .entry(text.into_owned())
                    .or_default()
                    .insert(key.clone());
            }
        }
    }

    /// Forget `row`, held under `key`. `row` must be the row as it was when it
    /// was added; the entries it produced are dropped, and an emptied value or
    /// column entry is pruned so the index never outgrows the rows.
    pub(super) fn remove(&mut self, key: &StoredRowKey, row: &BTreeMap<String, TypedValue>) {
        for column in &self.columns {
            let Some(text) = row.get(column).and_then(key_text) else { continue };
            let Some(values) = self.by_column.get_mut(column) else { continue };
            if let Some(keys) = values.get_mut(text.as_ref()) {
                keys.remove(key);
                if keys.is_empty() {
                    values.remove(text.as_ref());
                }
            }
            if values.is_empty() {
                self.by_column.remove(column);
            }
        }
    }

    /// Rebuild over `columns` from every row of `rows`: after the indexed
    /// columns change, or a change that rewrites the stored values of many
    /// rows at once (a column backfill or drop).
    pub(super) fn rebuild(
        &mut self,
        columns: BTreeSet<String>,
        rows: &BTreeMap<StoredRowKey, BTreeMap<String, TypedValue>>,
    ) {
        self.columns = columns;
        self.by_column.clear();
        for (key, row) in rows {
            self.add(key, row);
        }
    }

    /// The candidate rows for a written `value` of `column`, or `None` when
    /// `column` is not indexed or `value` is not `Text`/`Uuid`. A row holding a
    /// value `stored_eq` to `value` is always among them.
    pub(super) fn rows_matching(&self, column: &str, value: &TypedValue) -> Option<BTreeSet<StoredRowKey>> {
        if !self.columns.contains(column) {
            return None;
        }
        let text = key_text(value)?;
        Some(self.rows_for(column, &text))
    }

    /// The `StoredRowKey`s that can satisfy `predicate`, in `StoredRowKey`
    /// order (the order a scan of `rows` visits them), or `None` when the
    /// predicate has no shape the index answers and the caller must scan.
    ///
    /// The result is a superset of the matches: the caller still evaluates the
    /// full predicate on each candidate. Answerable shapes:
    /// - `Eq(column, Text | Uuid)` on an indexed column: the rows holding
    ///   that value.
    /// - `In(column, values)` on an indexed column with every member `Text` or
    ///   `Uuid`: the union of the members' rows (an empty list: no rows).
    /// - `Literal(p)`: what `p` yields (the wrapper only changes SQL rendering).
    /// - `And(ps)`: what the first conjunct that yields candidates yields
    ///   (nested `And`s included); the rest are checked by the full evaluation.
    ///
    /// Anything else, including `Or`, `Not`, `Neq`, the range and pattern
    /// operators, and an `Eq` or `In` on a `Null`, `Int` or other non-text
    /// operand, returns `None`.
    pub(super) fn candidates(&self, predicate: &StoragePredicate) -> Option<BTreeSet<StoredRowKey>> {
        match predicate {
            StoragePredicate::Eq(column, value) => self.rows_matching(&column.name, value),
            StoragePredicate::In(column, values) if self.columns.contains(&column.name) => {
                let mut found = BTreeSet::new();
                for value in values {
                    // One member the index cannot answer sends the whole
                    // predicate to a scan: the index must not hide its matches.
                    found.extend(self.rows_matching(&column.name, value)?);
                }
                Some(found)
            }
            StoragePredicate::Literal(inner) => self.candidates(inner),
            StoragePredicate::And(conjuncts) => {
                conjuncts.iter().find_map(|conjunct| self.candidates(conjunct))
            }
            _ => None,
        }
    }

    /// The rows holding `text` in `column`, empty when none do.
    fn rows_for(&self, column: &str, text: &str) -> BTreeSet<StoredRowKey> {
        self.by_column
            .get(column)
            .and_then(|values| values.get(text))
            .cloned()
            .unwrap_or_default()
    }
}
