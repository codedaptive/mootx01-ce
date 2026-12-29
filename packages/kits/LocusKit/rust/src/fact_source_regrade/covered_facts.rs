use super::*;

/// The source's stored facts the re-grade can write: active, pending and
/// contested, and accepted too when `including_accepted` (the source's write
/// tightens). Read through `sourceDrawerID` (indexed) and filtered here, so no
/// generated column is needed.
pub fn covered_facts(source_id: &str, rows: &dyn RowStore, including_accepted: bool) -> StorageResult<Vec<StorageRow>> {
    let facts = rows.query(
        "kg_facts",
        Some(&crate::id_binding::text_id_eq(Column::new("kg_facts", "sourceDrawerID"), source_id)),
        &[OrderClause::new(Column::new("kg_facts", "id"), OrderDirection::Ascending)],
        None,
        None,
    )?;
    Ok(facts
        .into_iter()
        .filter(|row| {
            let adjective = bits(row.get("adjectiveBitmap"));
            covers(adjective) || (including_accepted && is_accepted(adjective))
        })
        .collect())
}
