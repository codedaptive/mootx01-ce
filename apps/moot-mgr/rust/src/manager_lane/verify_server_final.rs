//! Checks the daemon's SCRAM server-final message (RFC 5802 §5.1): the daemon proves its
//! verifier before moot-mgr uses the session.

use base64::{engine::general_purpose::STANDARD, Engine};

use super::manager_lane_error::ManagerLaneError;

/// Accept only a first attribute "v=<base64>" equal to `expected`, compared in constant
/// time (the lengths are public). A server error ("e=..."), a missing or garbled verifier,
/// a signature of another length (SHA-1's 20 bytes) or a mismatch is `DaemonNotVerified`.
pub(crate) fn verify_server_final(raw: &str, expected: &[u8]) -> Result<(), ManagerLaneError> {
    let signature = raw.split(',').next().and_then(|first| first.strip_prefix("v=")).and_then(|text| STANDARD.decode(text).ok());
    match signature {
        Some(signature) if constant_time_equal(&signature, expected) => Ok(()),
        _ => Err(ManagerLaneError::DaemonNotVerified),
    }
}

/// The bytes are compared without an early exit.
fn constant_time_equal(lhs: &[u8], rhs: &[u8]) -> bool {
    lhs.len() == rhs.len() && lhs.iter().zip(rhs).fold(0u8, |difference, (a, b)| difference | (a ^ b)) == 0
}
