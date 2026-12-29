use super::*;

/// The `adjectiveBitmap` an inbound drawers, kg_facts or tunnels row sends
/// (tunnels: LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Refusals,
/// Tunnels): `None` when it sends none. Four refusals, each naming the field
/// and never the value:
/// - `StorageError::TypeMismatch` when it is not an Int or Bitmap, because
///   storage coercion (SQLite INTEGER affinity) would otherwise store a text or
///   real number as the peer's access bits past the re-grade;
/// - `StorageError::ConstraintViolation` when its sensitivity field (bits
///   6-11) is not one of [`SENSITIVITY_TIERS`], or its trust field (bits
///   18-23) is not one of [`TRUST_VALUES`] ([`undeclared_access`];
///   LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Refusals). A local drawer write files declared values:
///   `audit_gate::admit` refuses any other value of the sensitivity and trust
///   slots (`FieldSlot::admits_value`, `AUDIT_SENSITIVITY_VALUES`,
///   `AUDIT_TRUST_VALUES`). Production fact writers copy a stored drawer's bits
///   (or 0), and the public `add_kg_fact` refuses what this refuses
///   ([`unfileable_access`]; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
///   Refusals). Admitted from a peer,
///   a raw between the tiers would decode as secret through the typed
///   accessors, rank as secret in the arrival merge, and be copied onto facts
///   by a re-grade; a trust raw above 6 would be refused by the `Trustworthy`
///   and `TrustAtMost` recall filters and read as ambient, the least trusted,
///   in the typed reader;
/// - `StorageError::ConstraintViolation` when it is secret (raw 48) and public
///   (raw 32), the combination I-22 forbids, which no row may carry; the tier
///   check alone would admit it.
pub fn readable_adjective(values: &BTreeMap<String, TypedValue>) -> StorageResult<Option<i64>> {
    let Some(bits) = sent_adjective(values)? else { return Ok(None) };
    if let Some(detail) = unfileable_access(bits) {
        return Err(StorageError::ConstraintViolation { detail: detail.to_string() });
    }
    Ok(Some(bits))
}

/// The `adjectiveBitmap` a row sends, `None` when none; `TypeMismatch` when it
/// is not an Int or Bitmap.
fn sent_adjective(values: &BTreeMap<String, TypedValue>) -> StorageResult<Option<i64>> {
    match values.get("adjectiveBitmap") {
        None => Ok(None),
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => Ok(Some(*v)),
        Some(other) => Err(StorageError::TypeMismatch {
            column: "adjectiveBitmap".to_string(),
            expected: ColumnType::Bitmap,
            actual: other.type_description().to_string(),
        }),
    }
}
