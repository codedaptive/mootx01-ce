// access.rs — ScopeKeyVault session-key access, revocation and held-key management.

use uuid::Uuid;

use substrate_kernel::hkdf;
use super::super::grant::{Grant, GrantError};
use super::{ScopeKeyVault, GRANT_SALT};

impl ScopeKeyVault {
    /// Derive a session key for an active mediated grant.
    ///
    /// Session key = HKDF(ikm=scope_key, salt=GRANT_SALT,
    ///                    info="session|{grant_id_uppercase_uuid}")
    ///
    /// The `now` parameter is used for expiry checking only — it does NOT appear
    /// in the HKDF info string.
    pub fn access(&self, grant: &Grant, now: f64) -> Result<Vec<u8>, GrantError> {
        if self.revoked.contains(&grant.id) {
            return Err(GrantError::GrantRevoked(grant.id));
        }
        // Expiry applies to every mode and is checked before the key lookup.
        if let Some(expiry) = grant.lifetime.expiry(grant.issued_at) {
            if now > expiry {
                return Err(GrantError::GrantExpired(grant.id));
            }
        }
        let Some(scope_key) = self.mediated_keys.get(&grant.id) else {
            return Err(GrantError::ScopeKeyUnavailable(grant.id));
        };
        // Session info = "session|{grant_id}": no grantee, no timestamp.
        let session_info = Self::session_info_bytes(grant.id);
        let session_key = hkdf::derive_key(scope_key.as_ref(), GRANT_SALT, &session_info, 32);
        Ok(session_key)
    }

    /// Revoke a grant: remove its scope key from the vault and record the id.
    pub fn revoke(&mut self, grant_id: Uuid) {
        self.mediated_keys.remove(&grant_id);
        self.revoked.insert(grant_id);
    }

    /// Whether the vault currently holds a scope key for `id`.
    pub fn holds_scope_key(&self, id: Uuid) -> bool {
        self.mediated_keys.contains_key(&id)
    }

    /// Remove a scope key from the vault without recording a revocation.
    ///
    /// Test helper for simulating vault-key loss (e.g. estate restart without
    /// key reload) so that mode-1 custody gate tests can verify CustodyRefused.
    /// Unlike `revoke`, this does NOT add the grant id to the revoked set —
    /// the grant remains active in the GrantStore; only the in-memory key is gone.
    pub fn remove_scope_key(&mut self, id: Uuid) {
        self.mediated_keys.remove(&id);
    }
}
