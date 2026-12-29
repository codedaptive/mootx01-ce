//! `ColumnSpec`: one partially-parsed entry of the `columns` argument.

use persistence_kit::types::ColumnType;

/// A partially-parsed column specification from the `columns` argument.
pub(super) struct ColumnSpec {
    pub(super) name: String,
    pub(super) column_type: Option<ColumnType>,
}
