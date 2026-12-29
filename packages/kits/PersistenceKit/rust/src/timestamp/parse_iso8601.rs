//! parse_iso8601: stored timestamp text to epoch milliseconds, through the one accept set.

/// Parse stored timestamp text to epoch MILLISECONDS: the one accept set both
/// ports read (PERSISTENCEKIT_SPEC I-3).
///
/// Accepts `YYYY-MM-DDTHH:MM:SS`, an optional `.` and one or more digits (any
/// length, floored to the millisecond), then `Z` or `+hh:mm` / `-hh:mm`
/// (applied): the canonical millisecond form and the whole-second form
/// (`2026-06-12T18:02:48.000Z`, `2026-06-12T18:02:48Z`) and offset forms.
/// Returns `None` for every other text; a caller that must fail loud converts
/// `None` into its own error (the SQLite reader raises
/// `StorageError::CorruptStoredValue`).
///
/// Hot-path note (cross-port): this parse runs on the Merkle-rollup read path,
/// which re-decodes every drawer in a room on each insert, O(N^2) times during
/// a large import. chrono's RFC 3339 parser is a compiled scan and cheap here,
/// and the accept-set check in front of it is a fixed byte scan. A platform ICU
/// formatter is avoided on this path (about 80% of CPU in a sampled import); the
/// accept set is hand-parsed instead.
///
/// `TypedValue::Timestamp` and the substrate's time fields (`filed_at`,
/// `event_time`) are i64 epoch milliseconds, the precision Swift's `Date`
/// carries, so the two ports store byte-identical text for the same instant.
///
/// ## One accept set (both ports)
///
/// chrono alone reads more than that: a lowercase `t` or `z`, a space
/// separator, a leap second with an offset, and an offset written with U+2212
/// MINUS SIGN. [`has_accepted_shape`] refuses every text outside the set before
/// chrono sees it, and chrono then checks the calendar (a real proleptic
/// Gregorian day, minute and second ranges). Pinned by the shared fixture
/// `Tests/Conformance/timestamp_text_refusals.tsv`.
pub fn parse_iso8601(s: &str) -> Option<i64> {
    if !has_accepted_shape(s) {
        return None;
    }
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|dt| dt.timestamp_millis())
}

/// The shape of the one accept set, checked byte by byte before chrono:
/// `YYYY-MM-DDTHH:MM:SS` with fixed-width ASCII digits and an uppercase `T`,
/// hour 00-23; an optional `.` and one or more digits; then either a final
/// uppercase `Z`, or exactly `+hh:mm` / `-hh:mm` (ASCII sign, with the colon)
/// with offset hour 00-23, offset minute 00-59 and a second field of 00-59,
/// because both ports read a leap second only before `Z`. Nothing may follow
/// the zone. Month, day, minute and second ranges are chrono's to check.
fn has_accepted_shape(s: &str) -> bool {
    let b = s.as_bytes();
    // Shortest accepted form "YYYY-MM-DDTHH:MM:SSZ" is 20 bytes.
    if b.len() < 20 {
        return false;
    }
    let digits = |from: usize, to: usize| b[from..to].iter().all(u8::is_ascii_digit);
    let two = |at: usize| u32::from(b[at] - b'0') * 10 + u32::from(b[at + 1] - b'0');
    if !(digits(0, 4) && b[4] == b'-' && digits(5, 7) && b[7] == b'-' && digits(8, 10) && b[10] == b'T'
        && digits(11, 13) && b[13] == b':' && digits(14, 16) && b[16] == b':' && digits(17, 19))
    {
        return false;
    }
    // Hour 24 (`T24:00:00`) and above are refused here rather than left to chrono,
    // so the whole shape rule is in one place.
    if two(11) > 23 {
        return false;
    }
    let mut at = 19;
    if b[at] == b'.' {
        at += 1;
        let start = at;
        while at < b.len() && b[at].is_ascii_digit() {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    match &b[at..] {
        [b'Z'] => true,
        [sign, h1, h2, b':', m1, m2]
            if (*sign == b'+' || *sign == b'-')
                && [h1, h2, m1, m2].iter().all(|d| d.is_ascii_digit()) =>
        {
            let hours = u32::from(h1 - b'0') * 10 + u32::from(h2 - b'0');
            let minutes = u32::from(m1 - b'0') * 10 + u32::from(m2 - b'0');
            hours <= 23 && minutes <= 59 && two(17) <= 59
        }
        _ => false,
    }
}
