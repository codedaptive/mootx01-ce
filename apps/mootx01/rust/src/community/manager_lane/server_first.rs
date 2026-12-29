//! `ServerFirst`: the gate's answer to the first step of the SCRAM-SHA-256
//! exchange.
//!
//! No test file of its own: a plain record with a redacted Debug;
//! start_exchange_tests.rs and finish_exchange_tests.rs pin its fields.

use std::fmt;

/// The answer to `start_exchange`.
pub struct ServerFirst {
    /// The exchange id: base64url, no padding, of 16 random bytes.
    pub exchange: String,
    /// `r=<client nonce><server nonce>,s=<base64 salt>,i=<iterations>`.
    pub server_first: String,
}

/// Names the type only: both fields belong to one exchange in progress.
impl fmt::Debug for ServerFirst {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ServerFirst").finish_non_exhaustive()
    }
}
