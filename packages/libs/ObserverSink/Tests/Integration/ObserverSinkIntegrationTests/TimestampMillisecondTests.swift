import Foundation
import Testing
import PersistenceKit
import SQLCipher
@testable import ObserverSink

private enum TimestampTestError: Error {
    case rawQuery(String)
}

private func timestampTestURL() throws -> URL {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("observer-sink-timestamp-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    return directory.appendingPathComponent("stats.sqlite")
}

private func rawTimestampText(at url: URL, sql: String) throws -> String {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    sqlite3_busy_timeout(db, 5_000)
    var statement: OpaquePointer?
    guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
        throw TimestampTestError.rawQuery("prepare failed: \(sql)")
    }
    defer { sqlite3_finalize(statement) }
    guard sqlite3_step(statement) == SQLITE_ROW,
          sqlite3_column_type(statement, 0) == SQLITE_TEXT,
          let text = sqlite3_column_text(statement, 0) else {
        throw TimestampTestError.rawQuery("expected one TEXT row: \(sql)")
    }
    let result = String(cString: text)
    guard sqlite3_step(statement) == SQLITE_DONE else {
        throw TimestampTestError.rawQuery("expected exactly one row: \(sql)")
    }
    return result
}

private func storedMetricTimestamp(_ seconds: Double) async throws -> String {
    let url = try timestampTestURL()
    defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    let store = try StatsStore(url: url)
    try await store.open()
    try await store.insertMetric(name: "timestamp", value: 1, tags: [:], ts: seconds, dropboxID: "box")
    await store.close()
    return try rawTimestampText(at: url, sql: "SELECT ts FROM metric_samples")
}

private func storedCutoffTimestamp(_ seconds: Double) async throws -> String {
    let url = try timestampTestURL()
    defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    let store = try StatsStore(url: url)
    try await store.open()
    try await store.deleteMetricsBefore(cutoff: Date(timeIntervalSince1970: seconds), now: Date(timeIntervalSince1970: 0))
    await store.close()
    return try rawTimestampText(at: url, sql: "SELECT value FROM control WHERE key = 'retention_cutoff'")
}

@Suite("Timestamp text at millisecond precision")
struct TimestampMillisecondTests {
    @Test func metricFractionalMilliseconds() async throws {
        #expect(try await storedMetricTimestamp(1_700_000_000.123) == "2023-11-14T22:13:20.123Z")
    }

    @Test func metricMillisecondCarry() async throws {
        #expect(try await storedMetricTimestamp(1_700_000_000.9996) == "2023-11-14T22:13:21.000Z")
    }

    @Test func metricNegativeFractionRoundsToEpoch() async throws {
        #expect(try await storedMetricTimestamp(-0.0004) == "1970-01-01T00:00:00.000Z")
    }

    @Test func metricCeilingCarryClamps() async throws {
        #expect(try await storedMetricTimestamp(253_402_300_799.9996) == "9999-12-31T23:59:59.999Z")
    }

    @Test func metricHalfMillisecondRoundsUp() async throws {
        #expect(try await storedMetricTimestamp(0.0625) == "1970-01-01T00:00:00.063Z")
    }

    @Test func eventFractionalMilliseconds() async throws {
        let url = try timestampTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let store = try StatsStore(url: url)
        try await store.open()
        try await store.insertEvent(kind: "capture", nounType: 1, rowID: "row", estate: "estate",
                                    ts: 1_700_000_000.123, dropboxID: "box")
        await store.close()
        #expect(try rawTimestampText(at: url, sql: "SELECT ts FROM event_samples") == "2023-11-14T22:13:20.123Z")
    }

    @Test func retentionCutoffFractionalMilliseconds() async throws {
        #expect(try await storedCutoffTimestamp(1_700_000_000.123) == "2023-11-14T22:13:20.123Z")
    }

    @Test func retentionCutoffFractionalBoundary() async throws {
        let url = try timestampTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let store = try StatsStore(url: url)
        try await store.open()
        for ts in [1_700_000_000.122, 1_700_000_000.123, 1_700_000_000.124] {
            try await store.insertMetric(name: "timestamp", value: 1, tags: [:], ts: ts, dropboxID: "box")
        }
        let cutoff = Date(timeIntervalSince1970: 1_700_000_000.123)
        let deleted = try await store.deleteMetricsBefore(cutoff: cutoff, now: cutoff)
        await store.close()
        let text = try rawTimestampText(
            at: url,
            sql: "SELECT json_group_array(ts) FROM (SELECT ts FROM metric_samples ORDER BY ts ASC)"
        )
        let timestamps = try JSONDecoder().decode([String].self, from: Data(text.utf8))
        #expect(deleted == 1)
        #expect(timestamps == ["2023-11-14T22:13:20.123Z", "2023-11-14T22:13:20.124Z"])
    }

    @Test func topologyGeneratedAtFractionalMilliseconds() async throws {
        let url = try timestampTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let store = try StatsStore(url: url)
        try await store.open()
        try await store.writeTopologySnapshot(
            estate: "e", generatedAt: Date(timeIntervalSince1970: 1_700_000_000.123),
            payload: Data("{}".utf8), fingerprint: nil
        )
        await store.close()
        #expect(try rawTimestampText(at: url, sql: "SELECT generated_at FROM topology_snapshots")
                == "2023-11-14T22:13:20.123Z")
    }

    @Test func aggregateFractionalMilliseconds() async throws {
        let url = try timestampTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let store = try StatsStore(url: url)
        try await store.open()
        try await store.insertMetric(name: "timestamp", value: 1, tags: [:], ts: 1_700_000_000.123, dropboxID: "box")
        let aggregates = try await store.queryMetricAggregatesByDropbox(forDropboxIDs: ["box"])
        await store.close()
        #expect(try #require(aggregates.first).lastMetricTs == "2023-11-14T22:13:20.123Z")
    }

    @Test func aggregatePreGregorianMatchesStoredTimestamp() async throws {
        let url = try timestampTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let store = try StatsStore(url: url)
        try await store.open()
        try await store.insertMetric(name: "timestamp", value: 1, tags: [:], ts: -15_000_000_000.123, dropboxID: "box")
        let aggregates = try await store.queryMetricAggregatesByDropbox(forDropboxIDs: ["box"])
        await store.close()
        let stored = try rawTimestampText(at: url, sql: "SELECT ts FROM metric_samples")
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: -15_000_000_000.123)) == "1494-09-01T21:19:59.877Z")
        #expect(stored == "1494-09-01T21:19:59.877Z")
        #expect(try #require(aggregates.first).lastMetricTs == stored)
        #expect(try #require(aggregates.first).lastMetricTs == "1494-09-01T21:19:59.877Z")
    }

    @Test func retentionCutoffPreGregorianMatchesCodec() async throws {
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: -15_000_000_000.123)) == "1494-09-01T21:19:59.877Z")
        #expect(try await storedCutoffTimestamp(-15_000_000_000.123) == "1494-09-01T21:19:59.877Z")
    }
}
