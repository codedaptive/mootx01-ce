use persistence_kit::types::Column;

use super::T_NODES;

/// Column reference shorthand for the nodes table.
pub(super) fn col(name: &str) -> Column {
    Column::new(T_NODES, name)
}
