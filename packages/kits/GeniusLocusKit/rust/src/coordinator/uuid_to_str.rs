//! `uuid_to_str`: Convert a raw `[u8; 16]` estate UUID to a hyphenated lowercase UUID string.

use super::*;

/// Convert a raw `[u8; 16]` estate UUID to a hyphenated lowercase UUID string.
///
/// Used by telemetry emit sites to produce a human-readable `estate_id` tag
/// without calling Uuid::new_v4 or any allocation unless monitoring is enabled.
#[inline]
pub(super) fn uuid_to_str(bytes: &[u8; 16]) -> String {
    Uuid::from_bytes(*bytes).to_string()
}
