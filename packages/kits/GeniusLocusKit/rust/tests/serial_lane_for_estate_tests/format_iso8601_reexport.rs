// codechi:test rit
// Vector 7: the crate root re-export of PersistenceKit's `format_iso8601`.

use genius_locus_kit::format_iso8601;

// ── Vector 7 ─────────────────────────────────────────────────────────────────

/// Vector 7. The crate root re-exports PersistenceKit's ISO-8601 formatter:
/// the epoch maps to the canonical zero, and a value with milliseconds
/// keeps all three fraction digits. The second value is 1_700_000_000 s
/// (2023-11-14T22:13:20Z) plus 123 ms.
#[test]
fn format_iso8601_reexported_from_glk_root() {
    assert_eq!(format_iso8601(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(format_iso8601(1_700_000_000_123), "2023-11-14T22:13:20.123Z");
}
