//! Decoding a drawer row's persisted content fingerprint.
use super::*;

/// Decodes the persisted `content_fingerprint` BLOB column. Fails loudly
/// (does not silently recompute or substitute a zero fingerprint) if the
/// column is missing or the wrong length — a row that reaches this path
/// without a fingerprint means a write path bypassed `drawer_values`/
/// `recomputed_fingerprint`, which is a programming error worth
/// surfacing, not papering over.
pub(super) fn stored_fingerprint(row: &StorageRow, drawer_id: &str) -> Result<Fingerprint256, LocusKitError> {
    match row.get("content_fingerprint") {
        Some(TypedValue::Blob(bytes)) => {
            Fingerprint256::from_wire_bytes(bytes).map_err(|_| {
                LocusKitError::InvalidContent(format!(
                    "drawer {} content_fingerprint is malformed (expected 32 bytes, got {})",
                    drawer_id,
                    bytes.len()
                ))
            })
        }
        _ => Err(LocusKitError::InvalidContent(format!(
            "drawer {} has no content_fingerprint (LocusKitSchema v9) — write path did not persist it",
            drawer_id
        ))),
    }
}
