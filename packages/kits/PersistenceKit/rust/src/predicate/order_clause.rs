//! `OrderClause`: one ORDER BY term, a column and its direction.

use super::OrderDirection;
use crate::types::Column;

#[derive(Debug, Clone)]
pub struct OrderClause {
    pub column: Column,
    pub direction: OrderDirection,
}

impl OrderClause {
    pub fn new(column: Column, direction: OrderDirection) -> Self {
        OrderClause { column, direction }
    }

    pub fn ascending(column: Column) -> Self {
        OrderClause {
            column,
            direction: OrderDirection::Ascending,
        }
    }

    pub fn descending(column: Column) -> Self {
        OrderClause {
            column,
            direction: OrderDirection::Descending,
        }
    }
}
