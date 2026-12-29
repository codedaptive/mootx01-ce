//! Table: one in-memory table's declaration, rows and column index.

use super::column_index::ColumnIndex;
use super::stored_row_key::StoredRowKey;
use crate::schema::TableDeclaration;
use crate::types::TypedValue;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(super) struct Table {
    pub(super) declaration: TableDeclaration,
    pub(super) rows: BTreeMap<StoredRowKey, BTreeMap<String, TypedValue>>,
    /// The declared indexes registered on this table: index name -> its
    /// columns. Filled from the schema's `indices` on every `open` and
    /// `migrate`, and by an `AddIndex` hop; a `DropIndex` hop removes its
    /// entry by name. Only the column lists matter here: uniqueness is not
    /// enforced and a partial index's predicate is not consulted.
    declared_indexes: BTreeMap<String, Vec<String>>,
    /// Equality index over the table's indexed columns (see
    /// [`Table::indexed_columns`]), maintained from the materialised row at
    /// every site that writes `rows`. It lives in `Table` so the whole-state
    /// snapshots (transaction rollback, migration restore points) carry it,
    /// and the registrations above, with the rows it describes.
    pub(super) column_index: ColumnIndex,
}

impl Table {
    /// An empty table for `declaration`, indexing its primary-key and
    /// unique-constraint columns until a declared index is registered.
    pub(super) fn new(declaration: TableDeclaration) -> Self {
        let mut table = Table {
            declaration,
            rows: BTreeMap::new(),
            declared_indexes: BTreeMap::new(),
            column_index: ColumnIndex::default(),
        };
        table.refresh_index();
        table
    }

    /// The columns the index covers: the declared primary-key columns, every
    /// column of every unique constraint, and every column of every registered
    /// declared index (composite, partial and unique alike, each column on its
    /// own). Indexing a column whatever its index's partial predicate says
    /// indexes a superset of that index's rows; the caller still evaluates the
    /// full query predicate on every candidate.
    fn indexed_columns(&self) -> BTreeSet<String> {
        let declaration = &self.declaration;
        declaration
            .primary_key
            .iter()
            .chain(declaration.unique_constraints.iter().flatten())
            .chain(self.declared_indexes.values().flatten())
            .cloned()
            .collect()
    }

    /// Rebuild the index when the indexed-column set has changed (a declared
    /// index registered or dropped); otherwise leave it as it is.
    fn refresh_index(&mut self) {
        let columns = self.indexed_columns();
        if columns != self.column_index.columns {
            self.column_index.rebuild(columns, &self.rows);
        }
    }

    /// Rebuild the index from every row, for a change that rewrites the stored
    /// values of many rows at once (a column backfill or drop).
    pub(super) fn reindex(&mut self) {
        let columns = self.indexed_columns();
        self.column_index.rebuild(columns, &self.rows);
    }

    /// Register declared index `name` over `columns`, replacing a registration
    /// of the same name, and rebuild the index if that changes its columns.
    pub(super) fn register_index(&mut self, name: &str, columns: &[String]) {
        self.declared_indexes.insert(name.to_string(), columns.to_vec());
        self.refresh_index();
    }

    /// Unregister declared index `name` if this table holds it, rebuilding the
    /// index if that changes its columns. A column still named by the primary
    /// key, a unique constraint or another declared index stays indexed.
    pub(super) fn unregister_index(&mut self, name: &str) {
        if self.declared_indexes.remove(name).is_some() {
            self.refresh_index();
        }
    }
}
