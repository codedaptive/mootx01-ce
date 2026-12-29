//! `ManagerLaneVerifier`: what the daemon keeps in place of the manager lane
//! password. The daemon never sees the password.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A SCRAM-SHA-256 verifier. Its JSON is Swift's `Codable` form: the keys
/// `algorithm`, `iterations`, `salt`, `storedKey` and `serverKey`, the bytes
/// as standard base64; other keys are ignored, a missing one is an error.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagerLaneVerifier {
    /// Always `ManagerLaneVerifier::ALGORITHM`.
    pub algorithm: String,
    /// Swift's `Int`, so a file either port wrote reads in the other.
    pub iterations: i64,
    /// `SALT_BYTES` bytes.
    #[serde(with = "super::base64_bytes")]
    pub salt: Vec<u8>,
    /// `SHA-256(ClientKey)`, `KEY_BYTES` bytes.
    #[serde(with = "super::base64_bytes")]
    pub stored_key: Vec<u8>,
    /// `HMAC(SaltedPassword, "Server Key")`, `KEY_BYTES` bytes.
    #[serde(with = "super::base64_bytes")]
    pub server_key: Vec<u8>,
}

impl ManagerLaneVerifier {
    /// SCRAM-SHA-256 (RFC 7677) over a PBKDF2-HMAC-SHA256 `SaltedPassword`.
    pub const ALGORITHM: &'static str = "scram-sha-256";
    /// A 16-byte random salt per verifier, so no two verifiers share a derivation.
    pub const SALT_BYTES: usize = 16;
    /// 32 bytes, the SHA-256 output size: `SaltedPassword`, `StoredKey` and `ServerKey`.
    pub const KEY_BYTES: usize = 32;
}

/// Shows the algorithm, the count and the field lengths, never a salt or key byte.
impl fmt::Debug for ManagerLaneVerifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagerLaneVerifier")
            .field("algorithm", &self.algorithm)
            .field("iterations", &self.iterations)
            .field("salt_bytes", &self.salt.len())
            .field("stored_key_bytes", &self.stored_key.len())
            .field("server_key_bytes", &self.server_key.len())
            .finish()
    }
}

#[cfg(test)] #[path = "manager_lane_verifier_tests.rs"] mod tests;
