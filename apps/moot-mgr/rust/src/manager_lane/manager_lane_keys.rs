//! The keys derived from one SaltedPassword (S-527 item 1): what moot-mgr holds, never the
//! password.

use std::fmt;

use sha2::{Digest, Sha256};

use super::hmac_sha256::hmac_sha256;
use super::scram_constants::KEY_BYTE_COUNT;

/// ClientKey, StoredKey and ServerKey. Debug prints `ManagerLaneKeys(<redacted>)`; there is
/// no Display and no Serialize, so no key byte reaches a log or the wire by formatting.
/// Equality lets the client tell whether the credential it used is still the one held.
#[derive(PartialEq, Eq)]
pub(crate) struct ManagerLaneKeys {
    pub(crate) client_key: [u8; KEY_BYTE_COUNT],
    pub(crate) stored_key: [u8; KEY_BYTE_COUNT],
    pub(crate) server_key: [u8; KEY_BYTE_COUNT],
}

impl ManagerLaneKeys {
    /// ClientKey = HMAC(SaltedPassword, "Client Key"), StoredKey = SHA256(ClientKey),
    /// ServerKey = HMAC(SaltedPassword, "Server Key").
    pub(crate) fn from_salted_password(salted_password: &[u8; KEY_BYTE_COUNT]) -> Self {
        let client_key = hmac_sha256(salted_password, b"Client Key");
        ManagerLaneKeys {
            client_key,
            stored_key: Sha256::digest(client_key).into(),
            server_key: hmac_sha256(salted_password, b"Server Key"),
        }
    }
}

impl fmt::Debug for ManagerLaneKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ManagerLaneKeys(<redacted>)")
    }
}
