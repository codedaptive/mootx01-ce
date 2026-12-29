use super::*;

pub(super) fn decode_exact_key(row: &StorageRow) -> Result<VectorExactKey, SynapseKitError> {
    let text = |column: &str| match row.get(column) {
        Some(TypedValue::Text(s)) => Ok(s.clone()),
        other => Err(SynapseKitError::DecodingFailure(format!("vectors.{column}: {other:?}"))),
    };
    let vector_index = match row.get("vector_index") {
        Some(TypedValue::Int(v)) => u32::try_from(*v).ok(),
        _ => None,
    }
    .ok_or_else(|| {
        SynapseKitError::DecodingFailure(format!("vectors.vector_index: {:?}", row.get("vector_index")))
    })?;
    Ok(VectorExactKey::new(text("item_id")?, vector_index, text("model_id")?))
}
