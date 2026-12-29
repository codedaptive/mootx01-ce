// EpochMillis.swift
//
// The one Date-to-milliseconds narrowing every Swift kit uses.
//
// A `Date` holds a Double count of seconds since 2001-01-01, and
// `timeIntervalSince1970` adds 978_307_200 to it. Neither step is exact for
// every millisecond, so `t * 1000` for an instant that is a whole millisecond
// often lands a hair below the integer. Truncating that (`Int64(t * 1000)`)
// reads one millisecond low; before 2001 that happens for a large share of
// millisecond values. The error is always far below half a millisecond, so
// rounding to nearest recovers the exact millisecond for every instant in the
// representable range. The conformance fixture
// `Tests/Conformance/epoch_millis_rounding.json` pins this rounding.

import Foundation

/// Epoch-millisecond conversions shared by every kit.
public enum EpochMillis {

    /// `date` as integer milliseconds since 1970-01-01T00:00:00Z, rounded to
    /// the nearest millisecond (halves away from zero, Swift `.rounded()`).
    ///
    /// Rounding, not truncation: see the file header. A NaN instant returns 0.
    /// An instant past the `Int64` millisecond range, including ±infinity,
    /// clamps to `Int64.max` / `Int64.min`, where a plain `Int64(Double)` would
    /// trap. The clamp means a corrupt `Date` yields a bounded value rather
    /// than a crash.
    public static func from(_ date: Date) -> Int64 {
        let millis = (date.timeIntervalSince1970 * 1000).rounded()
        if millis.isNaN { return 0 }
        // Double(Int64.max) is exactly 2^63, one past Int64.max, so anything
        // below it converts without trapping; -2^63 is Int64.min itself.
        if millis >= Double(Int64.max) { return .max }
        if millis <= Double(Int64.min) { return .min }
        return Int64(millis)
    }
}
