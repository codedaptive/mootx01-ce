use super::*;

pub(super) fn subject_debt_order() -> [OrderClause; 2] {
    [
        OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Ascending),
        OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending),
    ]
}
