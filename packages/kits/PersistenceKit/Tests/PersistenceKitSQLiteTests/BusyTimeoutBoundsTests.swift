// BusyTimeoutBoundsTests.swift
//
// The configured busy timeout (`BackendConfiguration.sqlite(url:busyTimeout:)`,
// seconds as a `TimeInterval`) reaches SQLite as whole milliseconds in an Int32
// through `SQLiteConnection.busyTimeoutMilliseconds(_:)`, on the ordinary open
// (`sqlite3_busy_timeout` right after the open, then `PRAGMA busy_timeout`) and
// on `admit(configuration:)`. A bare
// `Int32(seconds * 1000)` traps for NaN, infinities and anything outside Int32,
// so the conversion clamps instead (house style: no unguarded narrowing).
//
// Each out-of-range value is opened through each open path here, and the
// effective timeout is read back from the storage's own connection
// (`PRAGMA busy_timeout`, through the internal `pragmaInt64` seam, hence
// `@testable`): every path must return normally and report the same value.
// Non-positive and NaN give 0 (SQLite: no busy handler); past Int32.max
// milliseconds gives Int32.max. Nothing contends for a lock here, so no case
// waits.

import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

/// An out-of-range busy timeout, in seconds, and the milliseconds SQLite must get.
enum BusyTimeoutBound: String, CaseIterable, Sendable {
    case negative
    case notANumber
    case positiveInfinity
    case hugeFinite

    /// The configured value.
    var seconds: TimeInterval {
        switch self {
        case .negative: return -1
        case .notANumber: return .nan
        case .positiveInfinity: return .infinity
        // 1e20 s is 1e23 ms: finite, and far past Int32.max (and Int64.max).
        case .hugeFinite: return 1e20
        }
    }

    /// The value `PRAGMA busy_timeout` must read back.
    var milliseconds: Int32 {
        switch self {
        case .negative, .notANumber: return 0
        case .positiveInfinity, .hugeFinite: return Int32.max
        }
    }
}

/// `first_run` at version 1: one table the initializers and the ordinary open write.
private let boundsSchema = SchemaDeclaration(
    kitID: "first_run", version: 1,
    tables: [TableDeclaration(name: "markers", columns: [.text("id")], primaryKey: ["id"])])

/// A plaintext configuration for `url` with `bound`'s busy timeout.
private func boundsConfiguration(_ url: URL, _ bound: BusyTimeoutBound) -> EstateConfiguration {
    EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: bound.seconds))
}

/// The busy timeout, in milliseconds, of `storage`'s own connection.
private func effectiveBusyTimeout(_ storage: SQLiteStorage) async throws -> Int64 {
    try await storage.backend.pragmaInt64("busy_timeout")
}

@Suite(.persistenceScratchDirectory)
struct BusyTimeoutBoundsTests {

    /// The conversion itself, at the edges: no input traps, in-range values
    /// truncate toward zero, and the Int32.max boundary is inclusive.
    @Test func millisecondsClampWithoutTrapping() {
        for bound in BusyTimeoutBound.allCases {
            #expect(SQLiteConnection.busyTimeoutMilliseconds(bound.seconds) == bound.milliseconds,
                    "\(bound.rawValue) (\(bound.seconds) s)")
        }
        #expect(SQLiteConnection.busyTimeoutMilliseconds(-.infinity) == 0)
        #expect(SQLiteConnection.busyTimeoutMilliseconds(0) == 0)
        #expect(SQLiteConnection.busyTimeoutMilliseconds(0.0005) == 0, "half a millisecond truncates to 0")
        #expect(SQLiteConnection.busyTimeoutMilliseconds(2.5) == 2500)
        #expect(SQLiteConnection.busyTimeoutMilliseconds(5) == 5000, "the backend default")
        #expect(SQLiteConnection.busyTimeoutMilliseconds(2_147_483) == 2_147_483_000)
        #expect(SQLiteConnection.busyTimeoutMilliseconds(Double(Int32.max) / 1000) == Int32.max)
        // The Rust twin's values, with its expected results.
        #expect(SQLiteConnection.busyTimeoutMilliseconds(1e300) == Int32.max)
        #expect(SQLiteConnection.busyTimeoutMilliseconds(2_147_484) == Int32.max, "just past the ceiling clamps")
        #expect(SQLiteConnection.busyTimeoutMilliseconds(0.0009) == 0, "under a millisecond is no wait")
        #expect(SQLiteConnection.busyTimeoutMilliseconds(0.25) == 250)
        #expect(SQLiteConnection.busyTimeoutMilliseconds(0.0019) == 1, "the fraction of a millisecond is dropped")
        #expect(SQLiteConnection.busyTimeoutMilliseconds(-0.0) == 0, "negative zero is no wait")
    }

    @Test(arguments: [
        ("database is locked", "sqlite open: busy timeout: database is locked"),
        ("bad parameter or other API misuse", "sqlite open: busy timeout: bad parameter or other API misuse"),
        ("", "sqlite open: busy timeout: "),
    ])
    func busyTimeoutFailure(sqliteError: String, expected: String) {
        #expect(SQLiteConnection.busyTimeoutFailure(sqliteError) == StorageError.backendError(underlying: expected))
    }

    /// Each open path (the ordinary open, and `admit` before and after `activate()`)
    /// takes `bound` and returns normally, and each connection reports the same
    /// effective busy timeout.
    @Test(arguments: BusyTimeoutBound.allCases)
    func everyOpenPathTakesTheBoundAndAgrees(_ bound: BusyTimeoutBound) async throws {
        let dir = try PersistenceScratchDirectory.directory("busy-\(bound.rawValue)")
        let expected = Int64(bound.milliseconds)

        // The ordinary open.
        let ordinaryURL = dir.appendingPathComponent("ordinary.sqlite")
        let ordinary = try SQLiteStorage(configuration: boundsConfiguration(ordinaryURL, bound))
        #expect(try await effectiveBusyTimeout(ordinary) == expected, "ordinary open")
        try await ordinary.open(schema: boundsSchema)
        _ = try await ordinary.rowStore.insert(table: "markers", values: ["id": .text("ordinary")])
        await ordinary.close()

        // The admission of that file, then its activation.
        let admitted = try #require(try SQLiteStorage.admit(configuration: boundsConfiguration(ordinaryURL, bound)))
        #expect(try await effectiveBusyTimeout(admitted) == expected, "admit")
        #expect(try await admitted.rowStore.count(table: "markers", where: nil) == 1)
        try await admitted.activate()
        #expect(try await effectiveBusyTimeout(admitted) == expected, "admit, then activate")
        await admitted.close()
    }
}
