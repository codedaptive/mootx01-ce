//! `EstateCoordinator::revoke_grant`: Revoke a grant for the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    /// Revoke a grant for the estate addressed by `handle`.
    ///
    /// Writes its effect before it reads the grant (GENIUSLOCUSKIT_SPEC
    /// § grant revocation order), so a grant with a stored value that does
    /// not decode is still revoked and cannot come back live when that value
    /// is repaired:
    /// 1. `exists` counts the id; an absent id is `GrantNotFound` and nothing
    ///    is written.
    /// 2. Any mediated key leaves the `ScopeKeyVault`, before and independent
    ///    of the storage write.
    /// 3. `revoked_at` is written where it is NULL (the first revocation
    ///    instant stands). A grant already revoked is left as it is and no
    ///    second audit entry is written.
    /// 4. The grant is read for the audit entry's custody token on a
    ///    best-effort basis: a failed read writes the entry with
    ///    `UNREADABLE_GRANT_CUSTODY_TOKEN`.
    ///
    /// `now` is Unix epoch seconds (Rust port). A storage failure in steps 1
    /// and 3, or in the audit write, is `StorageFailure`; an exhausted
    /// audit-stamp generator is `CounterExhausted`.
    pub fn revoke_grant(
        &mut self,
        handle: &EstateHandle,
        grant_id: Uuid,
        now: f64,
    ) -> Result<(), GrantError> {
        let store = self.grant_stores.get_mut(handle)
            .ok_or(GrantError::GrantNotFound(grant_id))?;
        if !store.exists(grant_id).map_err(|e| GrantError::StorageFailure(e.to_string()))? {
            return Err(GrantError::GrantNotFound(grant_id));
        }
        if let Some(vault) = self.scope_vaults.get_mut(handle) {
            vault.revoke(grant_id);
        }
        let store = self.grant_stores.get_mut(handle)
            .ok_or(GrantError::GrantNotFound(grant_id))?;
        // revoke_at_unix writes the f64 Unix epoch seconds as a native
        // millisecond timestamp. A storage failure reports itself. Already
        // revoked: the first revocation and its audit entry stand.
        if !store.revoke_at_unix(grant_id, now)
            .map_err(|e| GrantError::StorageFailure(e.to_string()))? {
            return Ok(());
        }
        // Best-effort read, after the revocation is durable and the key is
        // gone: any failure (a value that does not decode, a storage error)
        // leaves the grant revoked and records that its custody detail could
        // not be read.
        let custody_token = match store.get(grant_id) {
            Ok(Some(stored)) => stored.grant.custody_mode.column_token(),
            _ => Self::UNREADABLE_GRANT_CUSTODY_TOKEN,
        };
        // Emit the grant-revoked audit entry after the revocation record is
        // written and the mode-1 key is dropped from the vault, so the
        // chain records the lifecycle close.
        self.append_grant_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::GrantRevoked,
            grant_id,
            custody_token,
            crate::audit::UnifiedAuditValue::Bitmap(Self::GRANT_ACTIVE_BIT),
            crate::audit::UnifiedAuditValue::Bitmap(0),
            substrate_types::epoch_millis::epoch_millis_from_secs(now),
        )?;
        Ok(())
    }
}
