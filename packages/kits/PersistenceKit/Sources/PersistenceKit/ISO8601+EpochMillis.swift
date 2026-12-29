// ISO8601+EpochMillis.swift
//
// The clamped epoch millisecond the durable backends store for a `Date`, and
// the `Date` the codec reads back for one.

import Foundation
import OSLog

extension ISO8601 {
    /// The epoch millisecond the durable backends store for `date`: the
    /// shared timestamp writer rule (PERSISTENCEKIT_SPEC I-3). SQLite prints
    /// it as text (`string(from:)`); PostgreSQL binds it as a native
    /// TIMESTAMPTZ of exactly `ms * 1000` microseconds. Both durable backends
    /// apply the same clamp to the integer milliseconds they receive;
    /// InMemory keeps the written value unchanged.
    ///
    /// ## Millisecond: the formatter's rounding, kept exactly
    ///
    /// The millisecond is `floor((timeIntervalSinceReferenceDate + 978307200)
    /// * 1000 + 0.5)`, the Double arithmetic CFDateFormatter performs before
    /// ICU prints the time. Keeping that arithmetic keeps every text this
    /// writer printed through the formatter byte-identical for instants from
    /// 1582-10-15 on, so no stored value changes. `TimestampTextEdgesTests`
    /// compares the two on a large sample to prove it.
    ///
    /// ## Write-boundary clamp (data-integrity invariant)
    ///
    /// The millisecond is clamped to [`minRoundTripMilliseconds`,
    /// `maxRoundTripMilliseconds`] (0001-01-01T00:00:00.000Z to
    /// 9999-12-31T23:59:59.999Z), so every value written can
    /// be read back. The ceiling keeps the fraction. A NaN `Date` has no
    /// instant at all; it is written as the epoch, 1970-01-01T00:00:00.000Z,
    /// the same value `EpochMillis.from` gives NaN. Each case logs a warning:
    /// the upstream source is the bug. Never traps.
    public static func epochMilliseconds(from date: Date) -> Int64 {
        // 978_307_200 s is 2001-01-01 (the reference date) after the epoch.
        let raw = (date.timeIntervalSinceReferenceDate + 978_307_200) * 1000 + 0.5
        if raw.isNaN {
            iso8601Log.warning(
                "ISO8601: timestamp is NaN; writing the epoch (1970-01-01T00:00:00.000Z). Investigate the upstream source."
            )
            return 0
        } else if raw < Double(minRoundTripMilliseconds) {
            // floor(raw) < min exactly when raw < min (min is an integer).
            iso8601Log.warning(
                "ISO8601: timestamp \((raw - 0.5) / 1000, privacy: .public) s is below year 0001 (RFC-3339 minimum); clamping to \(minRoundTripMilliseconds, privacy: .public) ms. Investigate the upstream source."
            )
            return minRoundTripMilliseconds
        } else if raw >= Double(maxRoundTripMilliseconds) + 1 {
            // floor(raw) > max exactly when raw >= max + 1. Both bounds are
            // exact Doubles (below 2^53).
            iso8601Log.warning(
                "ISO8601: timestamp \((raw - 0.5) / 1000, privacy: .public) s exceeds year 9999 (RFC-3339 maximum); clamping to \(maxRoundTripMilliseconds, privacy: .public) ms. Investigate the upstream source."
            )
            return maxRoundTripMilliseconds
        }
        // In range, so the conversion cannot trap.
        return Int64(raw.rounded(.down))
    }

    /// The `Date` the codec reads for an epoch millisecond: the same `Date`
    /// `date(from:)` returns for that millisecond's text, bit for bit, so a
    /// backend that stores integers (PostgreSQL's TIMESTAMPTZ) reads back the
    /// value SQLite reads from text. `epochMilliseconds(from:)` recovers
    /// `millis` exactly for every millisecond in the round-trip bounds.
    ///
    /// ## Construction: whole second plus millisecond, on the reference scale
    ///
    /// The instant is split by floor division into the whole Unix second at
    /// or below it and the 0...999 millisecond inside that second, so a
    /// pre-1970 instant splits as its text does (`-1` ms is
    /// 1969-12-31T23:59:59.999Z: second -1, millisecond 999). The second is
    /// moved to the reference-date scale `Date` stores as an integer, and only
    /// then is the millisecond added in Double: one rounding, the one
    /// `date(from:)` performs. Building it any other way, for example from
    /// Double microseconds since 2000-01-01 as PostgresNIO's `Date` decoder
    /// does, rounds differently and differs in the last bit for many instants
    /// outside about 2018 to 2027.
    ///
    /// No clamp and no range check here: the PostgreSQL reader refuses a
    /// millisecond outside [`minRoundTripMilliseconds`,
    /// `maxRoundTripMilliseconds`] before it builds a `Date` (I-3). The
    /// whole second is an exact Double for every `millis` below 2^53 seconds
    /// in magnitude, far beyond the round-trip bounds; beyond that the
    /// conversion still cannot trap.
    public static func date(epochMilliseconds millis: Int64) -> Date {
        let (quotient, remainder) = millis.quotientAndRemainder(dividingBy: 1000)
        // Swift's division truncates toward zero; a negative remainder means
        // the instant is before a whole second, so borrow one second.
        let unixSecond = remainder < 0 ? quotient - 1 : quotient
        let millisecond = remainder < 0 ? remainder + 1000 : remainder
        // 978_307_200 s is 2001-01-01 (the reference date) after the epoch.
        // `unixSecond` is at most about 9.2e15 in magnitude, so subtracting
        // the offset cannot overflow Int64.
        return Date(timeIntervalSinceReferenceDate: Double(unixSecond - 978_307_200) + Double(millisecond) / 1000)
    }
}
