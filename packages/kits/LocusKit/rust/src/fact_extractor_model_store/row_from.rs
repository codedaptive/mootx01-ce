use super::*;

pub(super) fn row_from(row: &StorageRow) -> Result<FactExtractorModelRow, LocusKitError> {
    let text = |key: &str| match row.get(key) {
        Some(TypedValue::Text(value)) => Ok(value.clone()),
        _ => Err(LocusKitError::CorruptStoredValue {
            table: T_MODELS.into(),
            column: key.into(),
            stored_text: "(null)".into(),
        }),
    };
    let int = |key: &str| match row.get(key) {
        Some(TypedValue::Int(value)) => Ok(*value),
        _ => Err(LocusKitError::CorruptStoredValue {
            table: T_MODELS.into(),
            column: key.into(),
            stored_text: "(null)".into(),
        }),
    };
    Ok(FactExtractorModelRow {
        recipe_id: text("recipe_id")?,
        provider_id: text("provider_id")?,
        model_id: text("model_id")?,
        model_version: text("model_version")?,
        schema_version: text("schema_version")?,
        extractor_kind: text("extractor_kind")?,
        maximum_input_characters: int("maximum_input_characters")?,
        maximum_facts_per_source: int("maximum_facts_per_source")?,
        state_bitmap: int("is_active")?,
    })
}
