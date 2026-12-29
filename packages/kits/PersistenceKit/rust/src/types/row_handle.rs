//! `RowHandle`: the handle insert and upsert return.

use super::RowKey;

/// Row handle returned from insert / upsert.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RowHandle {
    pub table: String,
    pub key: RowKey,
}

impl RowHandle {
    pub fn new(table: impl Into<String>, key: RowKey) -> Self {
        RowHandle {
            table: table.into(),
            key,
        }
    }
}
