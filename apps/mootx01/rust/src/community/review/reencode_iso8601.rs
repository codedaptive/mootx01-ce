//! `reencode_iso8601`: a stored review timestamp re-encoded the way Swift
//! writes it.

use persistence_kit::timestamp::{format_iso8601, parse_iso8601};

/// Swift's `parseISO8601` then `iso8601Encode`: stored text read with or
/// without fractional seconds, written back as `YYYY-MM-DDTHH:MM:SS.fffZ`, so
/// `2026-08-23T09:00:00Z` answers `2026-08-23T09:00:00.000Z`. `None` when the
/// text is no timestamp.
pub(super) fn reencode_iso8601(text: &str) -> Option<String> {
    parse_iso8601(text).map(format_iso8601)
}

#[cfg(test)] #[path = "reencode_iso8601_tests.rs"] mod tests;
