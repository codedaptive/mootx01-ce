// PostgresTimestampCell.swift
//
// The TIMESTAMPTZ read: stored microseconds floored to the millisecond.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

/// A TIMESTAMPTZ read: the stored microseconds floored to the epoch
/// millisecond, and the codec's `Date` for it (`ISO8601.date(epochMilliseconds:)`,
/// PERSISTENCEKIT_SPEC I-3), or `corruptStoredValue` when that millisecond
/// is outside the codec's round-trip range. Every `.timestamp` cell is read
/// through this: the row reader (`decodeCell`) and the strict snapshot
/// reader, with the same floor, range and error text.
///
/// Why not decode a `Date`: PostgresNIO's `Date` decoder builds it as
/// `2000-01-01 + Double(microseconds) / 1e6`, which rounds differently from
/// the codec and differs in the last bit for many instants outside about
/// 2018 to 2027. The millisecond survives, but the `Date` does not compare
/// equal to the one SQLite reads, and a value that prints Double digits (the
/// GeniusLocusKit grant signing token, GENIUSLOCUSKIT_SPEC I-9c) prints
/// different text. A sub-millisecond value a foreign writer stored would also
/// round to the nearest millisecond when written back, where the text codec
/// floors it.
///
/// Why refuse rather than clamp: no kit writer stores
/// a value outside 0001-9999 (both clamp on write), so one there was written
/// by something else, and a clamped read would hand back an instant that was
/// never stored. The range accepted is exactly the write clamp's, so every
/// value a read returns writes back unchanged through every backend.
///
/// Kept apart from `PostgresTimestampMillis` because the decoded
/// millisecond is not clamped and may be outside the range that type's
/// encoder relies on. The range check is in `date(table:column:)`, outside
/// the `PostgresDecodable` initializer, so the refusal reaches the caller as
/// the `StorageError` itself rather than as a driver decode failure.
struct PostgresTimestampCell: PostgresDecodable {
    /// The stored value: microseconds since 2000-01-01T00:00:00Z, as
    /// PostgreSQL keeps it (`Int64.max` is its `infinity`, `Int64.min` its
    /// `-infinity`). Kept so a refusal can name it.
    let microseconds: Int64

    /// Epoch milliseconds: the stored microseconds floored to the millisecond.
    let millis: Int64

    /// The codec's `Date` for `millis`, bit-identical to the one
    /// `ISO8601.date(from:)` reads from the same millisecond's text, when
    /// `millis` is within [`ISO8601.minRoundTripMilliseconds`,
    /// `ISO8601.maxRoundTripMilliseconds`]. Otherwise throws
    /// `corruptStoredValue` naming `table`, `column` and the stored value
    /// (`outOfRangeText`); never clamps.
    func date(table: String, column: String) throws -> Date {
        guard (ISO8601.minRoundTripMilliseconds...ISO8601.maxRoundTripMilliseconds).contains(millis) else {
            throw StorageError.corruptStoredValue(
                table: table, column: column, storedText: Self.outOfRangeText(microseconds: microseconds)
            )
        }
        return ISO8601.date(epochMilliseconds: millis)
    }

    static func outOfRangeText(microseconds: Int64) -> String {
        let value: String
        switch microseconds {
        case .max: value = "infinity"
        case .min: value = "-infinity"
        default: value = "\(microseconds) microseconds since 2000-01-01T00:00:00Z"
        }
        return "postgres read failed: timestamp \(value) is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"
    }

    /// Decodes the binary form, an Int64 count of microseconds since
    /// 2000-01-01T00:00:00Z, for the server types PostgresNIO's `Date` decoder
    /// accepts as an instant (`.timestamp`, `.timestamptz`). Anything else is
    /// refused with the error codes that decoder uses, so a malformed cell
    /// still surfaces as a decode failure (`decodeCell` maps it to
    /// `corruptStoredValue`).
    init<JSONDecoder: PostgresJSONDecoder>(
        from buffer: inout ByteBuffer,
        type: PostgresDataType,
        format: PostgresFormat,
        context: PostgresDecodingContext<JSONDecoder>
    ) throws {
        guard type == .timestamptz || type == .timestamp else {
            throw PostgresDecodingError.Code.typeMismatch
        }
        guard buffer.readableBytes == 8, let microseconds = buffer.readInteger(as: Int64.self) else {
            throw PostgresDecodingError.Code.failure
        }
        self.microseconds = microseconds
        self.millis = Self.epochMillis(microseconds: microseconds)
    }

    static func isOutOfRangeText(_ storedText: String) -> Bool {
        let prefix = "postgres read failed: timestamp "
        let suffix = " is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"
        guard storedText.hasPrefix(prefix), storedText.hasSuffix(suffix) else { return false }
        let microseconds: Int64?
        switch storedText.dropFirst(prefix.count).dropLast(suffix.count) {
        case "infinity": microseconds = .max
        case "-infinity": microseconds = .min
        case let value: microseconds = value.hasSuffix(" microseconds since 2000-01-01T00:00:00Z")
            ? Int64(value.dropLast(" microseconds since 2000-01-01T00:00:00Z".count)) : nil
        }
        guard let microseconds, outOfRangeText(microseconds: microseconds) == storedText else { return false }
        return !(ISO8601.minRoundTripMilliseconds...ISO8601.maxRoundTripMilliseconds)
            .contains(epochMillis(microseconds: microseconds))
    }

    private static func epochMillis(microseconds: Int64) -> Int64 {
        let (quotient, remainder) = microseconds.quotientAndRemainder(dividingBy: 1000)
        return (remainder < 0 ? quotient - 1 : quotient) + PostgresTimestampMillis.postgresEpochMillis
    }
}
