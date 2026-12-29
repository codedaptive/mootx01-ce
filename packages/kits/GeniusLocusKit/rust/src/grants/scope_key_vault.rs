// scope_key_vault.rs — Scope-key vault and custody-mode scope-key derivation.
//
// Key derivation chain:
//   Mode 1 (Mediated): HKDF(ikm=identity_key_raw, salt="mootx01.grant.scope-key.v1",
//                           info="scope|{grant_id_uppercase_uuid}") → 32-byte scope key.
//   Mode 2 (HandedOver): HKDF with info="scope|{grant_id}|{grantee_id}", both uppercase
//                        hyphenated UUID strings. Scope key returned to caller, not held.
//   Mode 3 (DecayDerived): seed = identity_key_raw ++ grant_id uppercase UUID string (NO SHA-256
//                          wrapping). Passed directly to ReferenceDecayShareProvider.
//                          Lagrange reconstruct → key_from_secret → 32 bytes returned.
//
// Session key derivation (access):
//   HKDF(ikm=mediated_scope_key, salt="mootx01.grant.scope-key.v1",
//        info="session|{grant_id_uppercase_uuid}") → 32-byte session key.
//   Note: NO grantee UUID, NO timestamp in the session info.
//
// All HKDF calls go through substrate_kernel::hkdf::derive_key (RFC 5869,
// in-repo, no external crates).
//
// The struct lives here so its pieces (`scope_key_vault/`) reach its private
// fields: `issue.rs` derives scope keys, `access.rs` derives session keys and
// manages held keys, `info_bytes.rs` builds the HKDF info strings.

use std::collections::{HashMap, HashSet};
use uuid::Uuid;
use zeroize::Zeroizing;

mod access;
mod info_bytes;
mod issue;
#[cfg(test)]
mod scope_key_vault_tests;

/// The fixed salt used for all grant scope-key derivations.
const GRANT_SALT: &str = "mootx01.grant.scope-key.v1";

/// Holds the in-custody scope keys for mode-1 (mediated) grants.
/// Mode-2 and mode-3 scope keys are computed on demand and returned
/// to the caller — they are never retained here.
///
/// There is no actor here: callers serialise access externally (single-threaded
/// coordinator context).
pub struct ScopeKeyVault {
    /// Grant-id → 32-byte scope key, held for mode-1 grants only.
    /// Wrapped in `Zeroizing` so key bytes are zeroed when an entry is dropped
    /// or removed on revoke, so scope-key material does not persist in heap memory.
    mediated_keys: HashMap<Uuid, Zeroizing<[u8; 32]>>,
    revoked: HashSet<Uuid>,
}

impl ScopeKeyVault {
    pub fn new() -> Self {
        ScopeKeyVault {
            mediated_keys: HashMap::new(),
            revoked: HashSet::new(),
        }
    }
}

impl Default for ScopeKeyVault {
    fn default() -> Self { Self::new() }
}
