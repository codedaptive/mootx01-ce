use super::*;

/// The encryption-pending notice for a registered estate, or `Ok(None)` when nothing is pending.
///
/// Read-only by construction: `EstateOpenPosture::encryption_pending` reads the
/// file header and lstats the key path, and never loads, mints or restores a key.
/// So `db list` and `db open` can name a pending encryption without a `resolve`
/// that could mint a key for an absent file.
pub(super) fn encryption_pending_notice(record: &EstateRecord) -> Result<Option<&'static str>, String> {
    let pending = EstateOpenPosture::encryption_pending(record).map_err(|e| e.to_string())?;
    Ok(pending.then_some(ENCRYPTION_PENDING_NOTICE))
}
