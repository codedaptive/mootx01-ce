use super::*;

pub(super) fn clear_extraction_debt(store: &dyn persistence_kit::RowStore) -> Result<usize, LocusKitError> {
    let carriers = store
        .query_projected(
            T_DRAWERS,
            &["id", "operationalBitmap"],
            Some(&StoragePredicate::BitmaskAll {
                column: Column::new(T_DRAWERS, "operationalBitmap"),
                mask: DrawerFeatureFlags::FACTS_EXTRACTED,
            }),
            &[],
            None,
            None,
        )
        .map_err(LocusKitError::Storage)?;
    let mut cleared = 0;
    for carrier in carriers {
        let Some(TypedValue::Text(id)) = carrier.get("id") else {
            continue;
        };
        let current = match carrier.get("operationalBitmap") {
            Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
            _ => 0,
        };
        let mut values = BTreeMap::new();
        values.insert(
            "operationalBitmap".into(),
            TypedValue::Bitmap(current & !(DrawerFeatureFlags::FACTS_EXTRACTED | DrawerFeatureFlags::FACTS_REJECTED)),
        );
        cleared += store
            .update(
                T_DRAWERS,
                values,
                &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.clone())), // id-binding: stored-row key
            )
            .map_err(LocusKitError::Storage)?;
    }
    Ok(cleared)
}
