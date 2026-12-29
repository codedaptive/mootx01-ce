use std::collections::HashMap;

use super::*;

pub(crate) fn preferred_drawers<'a>(
    rows: &dyn RowStore,
    ids: &[&'a str],
) -> Result<HashMap<&'a str, Result<Drawer, LocusKitError>>, LocusKitError> {
    let spellings: Vec<_> = texts_id_spellings(ids).into_iter().map(TypedValue::Text).collect();
    let found = persistence_kit::query_in_chunks(rows, T_DRAWERS, &Column::new(T_DRAWERS, "id"), &spellings, None)
        .map_err(LocusKitError::Storage)?;
    Ok(ids
        .iter()
        .filter_map(|id| preferred_row(&found, "id", id).map(|row| (*id, drawer_from_row(row))))
        .collect())
}
