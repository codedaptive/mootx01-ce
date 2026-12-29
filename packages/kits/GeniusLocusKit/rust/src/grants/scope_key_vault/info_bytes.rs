// info_bytes.rs — the HKDF `info` strings for ScopeKeyVault's scope-key and
// session-key derivations.

use uuid::Uuid;

use super::ScopeKeyVault;

impl ScopeKeyVault {
    /// The HKDF `info` bytes for scope-key derivation.
    ///
    /// Mode 1 (no grantee): `"scope|{grant_id}"`, the grant ID only.
    /// Mode 2 and mode 4 (with grantee): `"scope|{grant_id}|{grantee_id}"`.
    ///
    /// Both UUID strings are uppercase hyphenated (e.g. "12345678-ABCD-..."); the
    /// uppercase form is part of the derived key and must not change.
    pub(super) fn info_bytes(grant_id: Uuid, grantee: Option<Uuid>) -> Vec<u8> {
        let grant_id_str = grant_id.to_string().to_uppercase();
        match grantee {
            Some(g) => {
                let grantee_str = g.to_string().to_uppercase();
                format!("scope|{grant_id_str}|{grantee_str}").into_bytes()
            }
            None => format!("scope|{grant_id_str}").into_bytes(),
        }
    }

    /// The HKDF `info` bytes for session-key derivation.
    ///
    /// Format: `"session|{grant_id}"` as UTF-8 bytes.
    /// NO grantee UUID. NO timestamp.
    pub(super) fn session_info_bytes(grant_id: Uuid) -> Vec<u8> {
        let grant_id_str = grant_id.to_string().to_uppercase();
        format!("session|{grant_id_str}").into_bytes()
    }
}
