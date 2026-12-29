//! `Column`: a (table, name) column reference.

/// Column reference: (table, name) pair used in predicates and
/// queries.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Column {
    pub table: String,
    pub name: String,
}

impl Column {
    pub fn new(table: impl Into<String>, name: impl Into<String>) -> Self {
        Column {
            table: table.into(),
            name: name.into(),
        }
    }
}
