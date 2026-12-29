// issue.rs — ScopeKeyVault::issue: scope-key derivation for each custody mode.

use zeroize::Zeroizing;

use substrate_kernel::hkdf;
use super::super::grant::{CustodyMode, Grant, GrantError};
use super::super::lagrange::{LagrangeDecayKey, ReferenceDecayShareProvider};
use super::{ScopeKeyVault, GRANT_SALT};

impl ScopeKeyVault {
    /// Issue a scope key for `grant` using the estate identity key's raw bytes.
    ///
    /// Returns the derived scope key for modes 2, 3, and 4 (returned to the
    /// grantee), or `None` for mode 1 (held inside the vault, not returned).
    pub fn issue(
        &mut self,
        grant: &Grant,
        identity_key_raw: &[u8],
    ) -> Result<Option<Vec<u8>>, GrantError> {
        match &grant.custody_mode {
            CustodyMode::Mediated => {
                // Mode 1: info = "scope|{grant_id}", no grantee.
                let info_bytes = Self::info_bytes(grant.id, None);
                let key_bytes = hkdf::derive_key(identity_key_raw, GRANT_SALT, &info_bytes, 32);
                let mut stored = Zeroizing::new([0u8; 32]);
                stored.copy_from_slice(&key_bytes);
                self.mediated_keys.insert(grant.id, stored);
                Ok(None)
            }

            CustodyMode::HandedOver => {
                // Mode 2: info = "scope|{grant_id}|{grantee_id}", so the handed-over
                // key is bound to its recipient.
                let info_bytes = Self::info_bytes(grant.id, Some(grant.grantee_estate_id));
                let key_bytes = hkdf::derive_key(identity_key_raw, GRANT_SALT, &info_bytes, 32);
                Ok(Some(key_bytes))
            }

            CustodyMode::DecayDerived {
                threshold,
                total_shares,
                drift_rate,
                experimental_ip_clearance_confirmed,
            } => {
                if !experimental_ip_clearance_confirmed {
                    return Err(GrantError::ExperimentalModeNotActivated);
                }
                // Seed = identity_key_raw ++ grant.id uppercase UUID string (NO SHA-256 wrapping).
                // The UUID string is uppercase hyphenated (e.g. "12345678-1234-1234-1234-123456789ABC").
                // The seed is passed DIRECTLY to ReferenceDecayShareProvider — it is NOT
                // hashed here. The provider's coefficient derivation hashes it internally
                // (SHA256(seed ++ "decay-coef-{i}")) to produce the sharing polynomial.
                let grant_id_str = grant.id.to_string().to_uppercase();
                // Allocate once so growth cannot leave a freed identity-seed copy.
                let mut seed = Zeroizing::new(Vec::with_capacity(identity_key_raw.len() + grant_id_str.len()));
                seed.extend_from_slice(identity_key_raw);
                seed.extend_from_slice(grant_id_str.as_bytes());

                let provider = ReferenceDecayShareProvider::new(
                    *threshold,
                    *total_shares,
                    drift_rate.clone(),
                    grant.issued_at,
                    &seed,
                );
                let key = LagrangeDecayKey::reconstruct(*threshold, &provider, grant.issued_at)?;
                Ok(Some(key.to_vec()))
            }

            CustodyMode::TimeAging(_) => {
                // Mode 4: the scope key is derived once and handed to the
                // recipient exactly as mode 2 — the time-aging policy
                // attenuates the *content level* on the recall path, not the
                // key. Binding to the grantee (mode-2 derivation) keeps a
                // mode-4 key from being usable by any other estate. The vault
                // retains nothing.
                let info_bytes = Self::info_bytes(grant.id, Some(grant.grantee_estate_id));
                let key_bytes = hkdf::derive_key(identity_key_raw, GRANT_SALT, &info_bytes, 32);
                Ok(Some(key_bytes))
            }
        }
    }
}
