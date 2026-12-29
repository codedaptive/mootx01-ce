//! `TableDeclaration`: one declared table, its builders and its column lookups.

use super::{ColumnDeclaration, ColumnRole};
use crate::generated_column::GeneratedColumn;

#[derive(Debug, Clone)]
pub struct TableDeclaration {
    pub name: String,
    pub columns: Vec<ColumnDeclaration>,
    pub primary_key: Vec<String>,
    pub unique_constraints: Vec<Vec<String>>,
    /// Computed columns derived from an expression over other
    /// columns in the same row. SQLite and PostgreSQL emit native
    /// STORED generated columns; InMemory materializes them on
    /// every row write. Index one with an ordinary IndexDeclaration
    /// that names it.
    pub generated_columns: Vec<GeneratedColumn>,
    /// When true, the table rejects UPDATE and DELETE. SQLite emits
    /// a BEFORE UPDATE / BEFORE DELETE trigger pair; PostgreSQL
    /// attaches a BEFORE UPDATE OR DELETE trigger; InMemory rejects
    /// in row update / delete with StorageError::AppendOnlyViolation.
    /// INSERT remains allowed.
    pub append_only: bool,
    /// When true, the hash-on-write hook computes a ContentHash for
    /// every insert, update, and upsert on this table's rows. The
    /// hash is supplied by a `ContentHashProvider` callback injected
    /// into `HashingRowStore`; PersistenceKit does not depend on
    /// substrate-lib or substrate-kernel (node-tree integrity).
    pub hashable: bool,
}

impl TableDeclaration {
    pub fn new(
        name: impl Into<String>,
        columns: Vec<ColumnDeclaration>,
        primary_key: Vec<String>,
    ) -> Self {
        TableDeclaration {
            name: name.into(),
            columns,
            primary_key,
            unique_constraints: Vec::new(),
            generated_columns: Vec::new(),
            append_only: false,
            hashable: false,
        }
    }

    pub fn with_unique_constraints(mut self, constraints: Vec<Vec<String>>) -> Self {
        self.unique_constraints = constraints;
        self
    }

    pub fn with_generated_columns(mut self, generated: Vec<GeneratedColumn>) -> Self {
        self.generated_columns = generated;
        self
    }

    pub fn append_only(mut self) -> Self {
        self.append_only = true;
        self
    }

    /// Marks this table for hash-on-write: every insert, update, and
    /// upsert computes a ContentHash via a caller-supplied callback
    /// (node-tree integrity).
    pub fn hashable(mut self) -> Self {
        self.hashable = true;
        self
    }

    /// Returns the column name tagged with `CreatedHlc` role, if any.
    pub fn created_hlc_column(&self) -> Option<&str> {
        self.columns
            .iter()
            .find(|c| c.role == Some(ColumnRole::CreatedHlc))
            .map(|c| c.name.as_str())
    }

    /// Returns the column name tagged with `TombstonedHlc` role, if any.
    pub fn tombstoned_hlc_column(&self) -> Option<&str> {
        self.columns
            .iter()
            .find(|c| c.role == Some(ColumnRole::TombstonedHlc))
            .map(|c| c.name.as_str())
    }

    /// True when the table declares a `CreatedHlc` column (a tombstone
    /// column is not required) and can participate in as-of filtering.
    pub fn supports_as_of_filter(&self) -> bool {
        self.created_hlc_column().is_some()
    }

    /// The names a projected read may name for this table: every declared
    /// column plus every generated column. The declaration machinery adds no
    /// implicit columns, so `row_id` or `hlc` appear only if declared. This is
    /// the `declared` set `validate_projected_columns` checks against.
    pub(crate) fn projectable_column_names(&self) -> std::collections::HashSet<String> {
        self.columns
            .iter()
            .map(|c| c.name.clone())
            .chain(self.generated_columns.iter().map(|g| g.name.clone()))
            .collect()
    }
}
