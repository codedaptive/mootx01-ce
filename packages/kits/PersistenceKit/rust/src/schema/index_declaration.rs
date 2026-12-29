//! `IndexDeclaration`: one declared index, its builders and its partial-index SQL.

use super::IndexCollation;
use crate::error::StorageError;
use crate::predicate::StoragePredicate;

#[derive(Debug, Clone)]
pub struct IndexDeclaration {
    pub name: String,
    pub table: String,
    pub columns: Vec<String>,
    pub unique: bool,
    /// Partial index: when set, only rows matching this predicate are
    /// indexed (`CREATE INDEX ... WHERE <predicate>`). A query uses the index
    /// only when its WHERE clause contains these same terms, so a kit
    /// declares the predicate value its query is built from rather than a
    /// copy. SQLite matches bound parameters against the index terms at
    /// prepare time, so a query may keep binding its values; it then
    /// re-checks each bound term against the table row. A query that must
    /// read the index alone wraps the predicate in `Literal`. `None` indexes
    /// every row. The InMemory backend keeps an equality index over every
    /// column of a declared index (and of the primary key and unique
    /// constraints) and uses it for equality and `In` lookups in query, count,
    /// update, delete and the upsert conflict search. It indexes every row
    /// whatever this predicate says (the full query predicate is still
    /// evaluated on each candidate) and does not enforce `unique`.
    pub predicate: Option<StoragePredicate>,
    /// Key collation. On PostgreSQL each key column that the schema declares
    /// `Text` on table `table` (in `columns` or `generated_columns`) is
    /// created `COLLATE "C"`; other key columns are unchanged, a table the
    /// schema does not declare gets no collation, and the partial `WHERE` is
    /// not collated. SQLite ignores it (its BINARY collation is byte order
    /// already), and so does InMemory. It enters the layout signature.
    /// `CREATE INDEX IF NOT EXISTS` leaves an existing index of the same name
    /// as it is, so collating an existing index needs a new name, or
    /// `DropIndex` then `AddIndex`.
    pub collation: Option<IndexCollation>,
}

impl IndexDeclaration {
    pub fn new(name: impl Into<String>, table: impl Into<String>, columns: Vec<String>) -> Self {
        IndexDeclaration {
            name: name.into(),
            table: table.into(),
            columns,
            unique: false,
            predicate: None,
            collation: None,
        }
    }

    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// Builder: make this a partial index over the rows matching `predicate`.
    pub fn with_predicate(mut self, predicate: StoragePredicate) -> Self {
        self.predicate = Some(predicate);
        self
    }

    /// Builder: create this index's text keys in `collation`.
    pub fn with_collation(mut self, collation: IndexCollation) -> Self {
        self.collation = Some(collation);
        self
    }

    /// The `WHERE` body of a partial index with every value written as a
    /// literal (index DDL cannot bind parameters), or `None` for a full
    /// index. The one rendering SQLite DDL, PostgreSQL DDL and the layout
    /// signature share; both SQL dialects accept it.
    ///
    /// Errors: `InvalidIdentifier` for a column name outside
    /// `[A-Za-z_][A-Za-z0-9_]*`; `InvalidQuery` for a predicate case or value
    /// an index predicate cannot hold (`In`, `LikePattern`, `Not`, a value that is
    /// not an integer or text).
    pub fn predicate_sql(&self) -> Result<Option<String>, StorageError> {
        self.predicate.as_ref().map(StoragePredicate::literal_sql).transpose()
    }
}
