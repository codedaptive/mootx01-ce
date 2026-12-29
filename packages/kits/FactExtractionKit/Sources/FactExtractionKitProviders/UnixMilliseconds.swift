// UnixMilliseconds.swift
//
// FactExtractionKit's one Date-to-milliseconds narrowing. The kit does not
// depend on SubstrateTypes, so it carries its own copy of the substrate rule
// (`EpochMillis.from` there, `epoch_millis_from_secs` in Rust): round to the
// nearest millisecond, never truncate. A `Date` is a Double that sits a hair
// below many whole-millisecond instants, and truncating reads the millisecond
// below; rounding recovers it. Used for every work-budget deadline the kit
// sends to a worker or compares with the wall clock.

import Foundation

/// Unix-millisecond conversion for FactExtractionKit providers.
enum UnixMilliseconds {

    /// `date` as Unix milliseconds, rounded to the nearest millisecond (halves
    /// away from zero). NaN returns 0 and a `Date` past the `Int64` millisecond
    /// range clamps to `Int64.max` / `Int64.min`, where a plain conversion
    /// would trap; no request carries such a date.
    static func from(_ date: Date) -> Int64 {
        let millis = (date.timeIntervalSince1970 * 1000).rounded()
        if millis.isNaN { return 0 }
        // Double(Int64.max) is exactly 2^63, one past Int64.max; -2^63 is Int64.min.
        if millis >= Double(Int64.max) { return .max }
        if millis <= Double(Int64.min) { return .min }
        return Int64(millis)
    }
}
