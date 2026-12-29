// PostgresTimestampMillis.swift
//
// The `.timestamp` bind: clamped epoch milliseconds as binary TIMESTAMPTZ.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

/// A `.timestamp` bind: the shared writer's clamped epoch millisecond
/// (`ISO8601.epochMilliseconds(from:)`, PERSISTENCEKIT_SPEC I-3) sent as a
/// binary TIMESTAMPTZ of exactly `ms * 1000` microseconds.
///
/// Why not bind the `Date`: PostgresNIO's `Date` encoder computes
/// `Int64(seconds since 2000-01-01 * 1e6)` in Double. That traps on a NaN date
/// or one beyond about ±292,000 years, applies no clamp (SQLite stops at
/// 9999-12-31T23:59:59.999Z), and can store .123 as .122999, which a
/// millisecond floor reads back as .122. Why not bind the text:
/// the columns are TIMESTAMPTZ, and a text parameter does not assign to one
/// without a cast at every SQL site. Integer microseconds have no calendar,
/// so the stored instant is the proleptic Gregorian one both text codecs use.
struct PostgresTimestampMillis: PostgresNonThrowingEncodable {
    /// Epoch milliseconds, already clamped to [0001-01-01, 9999-12-31T23:59:59.999Z].
    let millis: Int64

    /// 2000-01-01T00:00:00Z, PostgreSQL's timestamp origin, in epoch milliseconds.
    static let postgresEpochMillis: Int64 = 946_684_800_000

    init(_ date: Date) { self.millis = ISO8601.epochMilliseconds(from: date) }

    static var psqlType: PostgresDataType { .timestamptz }
    static var psqlFormat: PostgresFormat { .binary }

    /// Microseconds since 2000-01-01. Within the clamp bounds this is at most
    /// about 2.5e17 in magnitude, far inside Int64, so it cannot overflow.
    var microsecondsSincePostgresEpoch: Int64 { (millis - Self.postgresEpochMillis) * 1000 }

    func encode<JSONEncoder: PostgresJSONEncoder>(
        into byteBuffer: inout ByteBuffer,
        context: PostgresEncodingContext<JSONEncoder>
    ) {
        byteBuffer.writeInteger(microsecondsSincePostgresEpoch)
    }
}
