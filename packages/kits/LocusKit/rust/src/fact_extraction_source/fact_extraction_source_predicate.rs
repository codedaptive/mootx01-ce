use super::*;

/// Storage form of [`Drawer::is_fact_extraction_source`], shared by debt
/// selection, publication, rejection and the rejected count so a superseded
/// source selected for extraction can always be settled.
pub(crate) fn fact_extraction_source_predicate() -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::IsNull(Column::new("drawers", "tombstonedAt")),
        StoragePredicate::Or(vec![
            declared_state_raws::membership(
                Column::new("drawers", "g_state_cluster"),
                declared_state_raws::CURRENTLY_BELIEVED,
            ),
            StoragePredicate::Eq(Column::new("drawers", "g_state_cluster"),
                TypedValue::Int(State::Superseded.raw_value())),
        ]),
    ])
}
