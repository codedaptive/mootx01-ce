use locus_kit::id_binding::{id_key, text_id_eq};
use persistence_kit::{Column, RowStore, StorageRow, TypedValue};

/// The drawer a work key's `source_id` names, with its stored id text. The
/// work key may carry a peer's spelling of the id (LOCUSKIT_SPEC § ID
/// binding), so every row either spelling matches is read and one is chosen:
/// the row stored as `source_id` byte for byte, else the first returned whose
/// id key matches.
pub(crate) fn source_drawer(rows: &dyn RowStore, source_id: &str) -> Result<Option<(StorageRow, String)>, String> {
    let candidates: Vec<(StorageRow, String)> = rows.query_projected("drawers",
        &["id", "content", "operationalBitmap", "tombstonedAt"], Some(&text_id_eq(Column::new("drawers", "id"), source_id)),
        &[], None, None).map_err(|e| e.to_string())?.into_iter()
        .filter_map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => { let id = id.clone(); Some((row, id)) }
            _ => None,
        }).collect();
    let key = id_key(source_id);
    let exact = candidates.iter().position(|(_, id)| id == source_id);
    Ok(exact.or_else(|| candidates.iter().position(|(_, id)| id_key(id) == key))
        .and_then(|index| candidates.into_iter().nth(index)))
}
