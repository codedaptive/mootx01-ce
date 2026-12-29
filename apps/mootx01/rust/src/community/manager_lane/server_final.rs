//! `ServerFinal`: the gate's answer to a finished SCRAM-SHA-256 exchange,
//! the server signature and the session token.
//!
//! No test file of its own: a plain record with a redacted Debug;
//! finish_exchange_tests.rs pins its fields and manager_lane_gate_tests.rs
//! its Debug.

use std::fmt;

/// The answer to `finish_exchange`.
pub struct ServerFinal {
    /// `v=<base64 ServerSignature>`, which moot-mgr checks before it uses the token.
    pub server_final: String,
    /// The session token: base64url, no padding, of 32 random bytes.
    pub token: String,
    /// Seconds until the token's idle expiry.
    pub expires_in: u64,
}

/// Shows `expires_in` only, never the signature or the token.
impl fmt::Debug for ServerFinal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ServerFinal").field("expires_in", &self.expires_in).finish_non_exhaustive()
    }
}
