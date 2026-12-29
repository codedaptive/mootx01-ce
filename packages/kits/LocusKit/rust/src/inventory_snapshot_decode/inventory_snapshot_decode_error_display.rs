use std::fmt;

use super::InventorySnapshotDecodeError;

impl fmt::Display for InventorySnapshotDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingColumn { table, column } => write!(f, "{table}.{column} is missing"),
            Self::InvalidValue { table, column, detail } => {
                write!(f, "{table}.{column} is invalid: {detail}")
            }
            Self::DuplicateNode { id } => write!(f, "nodes contains duplicate id {id}"),
            Self::InvalidAncestry { drawer_id, detail } => {
                write!(f, "drawer {drawer_id} has invalid ancestry: {detail}")
            }
        }
    }
}
