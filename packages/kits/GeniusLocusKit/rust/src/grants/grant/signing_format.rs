// signing_format.rs — the number and instant formatting every grant signing
// token shares: Swift-compatible `f64` text and Apple reference-date seconds.

/// Format an `f64` for the canonical signing payload, matching Swift's
/// `String(Double)` output byte for byte.
///
/// Swift always includes at least one fractional digit for finite values
/// (e.g. `1.0`, `1700000000.0`). Rust's `f64` `Display` omits the fractional
/// part for whole numbers (e.g. `1`, `1700000000`), which would change the
/// signed bytes of any whole-number field such as `inference_remaining_budget`
/// at `1.0` or `issued_at` on an exact second boundary.
///
/// If `Display` output contains no `.`, `.0` is appended. Fractional values
/// (e.g. `0.99`, `0.5`) already contain `.` and pass through unchanged, since
/// both sides use the shortest round-trip form for them.
///
/// Range assumption: this normalization matches Swift's `String(Double)` only
/// within the practical signing-value range — grant budgets (0.0–1.0) and
/// reference-date timestamps in seconds (~1e9). For |v| ≳ 1e15 Swift switches
/// to scientific notation while this helper stays in integer form, so the two
/// legs would diverge. Values that large are out of scope for any real budget or timestamp.
pub(super) fn format_f64_payload(v: f64) -> String {
    let s = v.to_string();
    if s.contains('.') { s } else { format!("{s}.0") }
}

/// Seconds from 1970-01-01 UTC to 2001-01-01 UTC, the Apple reference date.
const REFERENCE_DATE_UNIX_SECS: i64 = 978_307_200;

/// The Apple reference-date seconds a signing token carries for an instant
/// held as Unix seconds (R-22).
///
/// The token must print the same digits Swift prints for the same instant, so
/// the value must be the same `f64` bit for bit, not merely close. A stored
/// instant is whole milliseconds; Swift's codec (`ISO8601.date(from:)`) builds
/// it on the reference scale as whole seconds plus `ms / 1000`, and this helper
/// rebuilds it with the same two operations from the recovered milliseconds.
/// A plain `unix - 978_307_200.0` rounds differently in the last bit for many
/// fractional instants, which would change the printed token.
///
/// An instant that is not a whole millisecond (one never stored) has no
/// stored Swift counterpart to match; it is shifted by plain subtraction.
pub(super) fn reference_date_seconds(unix: f64) -> f64 {
    let millis = (unix * 1000.0).round();
    // Whole-millisecond test: the value is exactly what the store's
    // `millis / 1000` read produces for those milliseconds.
    if millis.is_finite() && millis.abs() < 9.0e15 && millis / 1000.0 == unix {
        let reference_millis = millis as i64 - REFERENCE_DATE_UNIX_SECS * 1000;
        // Euclidean split keeps the millisecond part in 0..1000 for instants
        // before 2001, as Swift's whole-second-plus-fraction form does.
        let whole = reference_millis.div_euclid(1000) as f64;
        let fraction = reference_millis.rem_euclid(1000) as f64 / 1000.0;
        whole + fraction
    } else {
        unix - REFERENCE_DATE_UNIX_SECS as f64
    }
}
