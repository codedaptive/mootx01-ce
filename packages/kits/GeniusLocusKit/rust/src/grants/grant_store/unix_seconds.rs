// unix_seconds.rs — ISO-8601 ↔ Unix epoch seconds helpers for the grant
// store, and the instant an unreadable `revoked_at` reads as.

use persistence_kit::timestamp::{parse_iso8601, MIN_ROUND_TRIP_MS};

/// The instant an unreadable `revoked_at` reads as: 0001-01-01T00:00:00.000Z
/// (the PersistenceKit write floor, `MIN_ROUND_TRIP_MS`) in Unix seconds. It
/// precedes every instant the store can hold, so a grant carrying it is
/// revoked under any comparison.
pub(crate) const UNREADABLE_REVOCATION_UNIX_SECS: f64 = (MIN_ROUND_TRIP_MS / 1000) as f64;

/// Epoch milliseconds (PersistenceKit `TypedValue::Timestamp`) to the f64
/// Unix seconds the grant subsystem uses, keeping the millisecond fraction.
pub(super) fn millis_to_unix_secs(ms: i64) -> f64 {
    ms as f64 / 1000.0
}

/// Stored ISO-8601 text to Unix seconds, through the shared PersistenceKit
/// codec (`timestamp::parse_iso8601`).
/// `None` for text that is not ISO-8601; each caller decides what that means.
pub(super) fn iso8601_text_to_unix_secs(s: &str) -> Option<f64> {
    parse_iso8601(s).map(millis_to_unix_secs)
}

/// The revocation instant a present `revoked_at` text reads as: its instant
/// when it parses, otherwise `UNREADABLE_REVOCATION_UNIX_SECS`. Text that
/// does not parse (empty included) is still a revocation record, so it reads
/// as revoked, never as live (GENIUSLOCUSKIT_SPEC grant revocation read rule).
pub(super) fn revoked_at_from_text(s: &str) -> f64 {
    iso8601_text_to_unix_secs(s).unwrap_or(UNREADABLE_REVOCATION_UNIX_SECS)
}
