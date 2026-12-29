use super::*;

/// The ceiling's inbound refusals, in order (module doc, rules 1-4), on every table.
pub(super) fn admit(values: &BTreeMap<String, TypedValue>, ceiling: AdjectiveSensitivity) -> StorageResult<()> {
    // 1. ASCII folding only, as SQLite folds column names and as the seam's
    // `refuse_case_variant_columns` does.
    if values.keys().any(|key| key != ADJECTIVE && key.eq_ignore_ascii_case(ADJECTIVE)) {
        return Err(StorageError::ConstraintViolation { detail: format!("{ADJECTIVE}: sent under another letter case") });
    }
    // 2. An adjectiveBitmap that is not an Int or Bitmap is refused (module doc, rule 2).
    let bits = match values.get(ADJECTIVE) {
        None => None,
        Some(TypedValue::Bitmap(bits)) | Some(TypedValue::Int(bits)) => Some(*bits),
        Some(other) => return Err(StorageError::TypeMismatch {
            column: ADJECTIVE.to_string(),
            expected: ColumnType::Bitmap,
            actual: other.type_description().to_string(),
        }),
    };
    // 3. A sensitivity field above the ceiling is refused (module doc, rule 3).
    if exceeds_ceiling(values, ceiling) {
        return Err(StorageError::ConstraintViolation {
            detail: format!("{ADJECTIVE}: the sensitivity field (bits 6-11) is above the sync ceiling"),
        });
    }
    // 4. A bitmap no row may hold is refused (module doc, rule 4).
    if let Some(detail) = bits.and_then(fact_source_regrade::unfileable_access) {
        return Err(StorageError::ConstraintViolation { detail: detail.to_string() });
    }
    Ok(())
}
