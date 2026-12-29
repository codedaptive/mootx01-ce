//! Parses the SCRAM server-first message (RFC 5802 §5.1), as the Swift
//! `ManagerLaneSCRAM.parseServerFirst` does.

use base64::{engine::general_purpose::STANDARD, Engine};

use super::manager_lane_error::ManagerLaneError;
use super::server_first::ServerFirst;

/// Parse "r=<nonce>,s=<salt>,i=<count>[,extensions]". The nonce must extend the client's
/// and be longer; the salt must be non-empty standard base64; the count must be positive
/// and fit Swift's 64-bit `Int` (i64), the policy check refusing every count but the lane's
/// own. A mandatory extension (a leading "m=") or any malformed attribute is
/// `BadResponse`.
pub(crate) fn parse_server_first(raw: &str, client_nonce: &str) -> Result<ServerFirst, ManagerLaneError> {
    let mut parts = raw.split(',');
    let nonce = parts.next().and_then(|part| part.strip_prefix("r="));
    let salt = parts.next().and_then(|part| part.strip_prefix("s=")).and_then(|text| STANDARD.decode(text).ok());
    let iterations = parts.next().and_then(|part| part.strip_prefix("i=")).and_then(|text| text.parse::<i64>().ok()).and_then(|count| u64::try_from(count).ok());
    match (nonce, salt, iterations) {
        (Some(nonce), Some(salt), Some(iterations))
            if nonce.starts_with(client_nonce) && nonce.len() > client_nonce.len() && !salt.is_empty() && iterations > 0 =>
        {
            Ok(ServerFirst { raw: raw.to_owned(), nonce: nonce.to_owned(), salt, iterations })
        }
        _ => Err(ManagerLaneError::BadResponse),
    }
}
