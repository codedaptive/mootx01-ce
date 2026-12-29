//! TypedValue accessors and the vault-class inheritance check.
use super::*;

/// Decode a nullable JSON column into its String form, tolerating every
/// representation a backend can hand back: `Json` bytes (the SQLite
/// BLOB path), `Text` (legacy TEXT storage / InMemory), and `Blob` (raw
/// bytes). NULL/absent yields `None`.
pub(super) fn opt_json_string_of(v: Option<&TypedValue>) -> Option<String> {
    match v {
        Some(TypedValue::Json(d)) => String::from_utf8(d.clone()).ok(),
        Some(TypedValue::Text(s)) => Some(s.clone()),
        Some(TypedValue::Blob(d)) => String::from_utf8(d.clone()).ok(),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// TypedValue accessors
// ---------------------------------------------------------------------------

pub(super) fn string_value_of(v: Option<&TypedValue>) -> String {
    match v {
        Some(TypedValue::Text(s)) => s.clone(),
        Some(TypedValue::Uuid(u)) => u.to_string(),
        _ => String::new(),
    }
}

/// The text of an optional TEXT column, `None` for any other value.
pub(super) fn opt_string_value_of(v: Option<&TypedValue>) -> Option<String> {
    match v {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Refuse a derived (vague) drawer that lacks the vault-class bit 30 when any
/// input (operational bitmap, actor) is vault-sourced: bit 30 or the
/// vault-import rule (LOCUSKIT_SPEC § operationalBitmap bit 30, derived
/// drawers).
pub(super) fn require_inherited_vault_class<'a>(
    derived: i64,
    mut inputs: impl Iterator<Item = (i64, &'a str)>,
) -> Result<(), LocusKitError> {
    if derived & DrawerFeatureFlags::IS_VAULT_CLASS == 0
        && inputs.any(|(bits, actor)| crate::vault_import_rule::is_vault_sourced(bits, Some(actor)))
    {
        return Err(LocusKitError::InvalidContent(
            "a vague drawer built from a vault-class drawer must carry isVaultClass (bit 30)".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn i64_value_of(v: Option<&TypedValue>) -> i64 {
    match v {
        Some(TypedValue::Int(i)) | Some(TypedValue::Bitmap(i)) | Some(TypedValue::Timestamp(i)) => {
            *i
        }
        Some(TypedValue::Bool(b)) => i64::from(*b),
        _ => 0,
    }
}

pub(super) fn opt_int_value_of(v: Option<&TypedValue>) -> Option<i64> {
    match v {
        Some(TypedValue::Int(i)) | Some(TypedValue::Bitmap(i)) | Some(TypedValue::Timestamp(i)) => {
            Some(*i)
        }
        _ => None,
    }
}

pub(super) fn stored_date_ms(
    table: &str,
    column: &str,
    v: Option<&TypedValue>,
) -> Result<i64, LocusKitError> {
    match v {
        Some(TypedValue::Timestamp(ms)) | Some(TypedValue::Int(ms)) => Ok(*ms),
        Some(TypedValue::Text(s)) if !s.is_empty() => persistence_kit::timestamp::parse_iso8601(s)
            .ok_or_else(|| LocusKitError::CorruptStoredValue {
                table: table.to_string(),
                column: column.to_string(),
                stored_text: s.clone(),
            }),
        _ => Ok(0),
    }
}

pub(super) fn opt_float_value_of(v: Option<&TypedValue>) -> Option<f64> {
    match v {
        Some(TypedValue::Float(f)) => Some(*f),
        Some(TypedValue::Int(i)) => Some(*i as f64),
        _ => None,
    }
}
