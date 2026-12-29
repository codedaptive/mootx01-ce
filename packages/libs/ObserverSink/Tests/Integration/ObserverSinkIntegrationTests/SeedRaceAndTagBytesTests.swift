// SeedRaceAndTagBytesTests.swift
//
// Two groups of StatsStore tests:
//
// 1. Lost-seed race (suite `ControlSeedRaceTests`). open() seeds each control
//    row only when its key is absent. Another writer can insert the same key in
//    the gap between the seed's fast-path read and its transaction. open() must keep the
//    winner's row and must not throw. The gap is entered through the internal
//    `seedInsertHook` seam, and the racing writer is a second SQLiteStorage
//    handle on the same file that inserts exactly one raw control row.
//
// 2. Tag JSON bytes (suite `TagJSONBytesTests`). OBSERVERSINK_SPEC §4.1 states
//    the rules: keys in bytewise UTF-8 order, `/` not escaped, no whitespace,
//    serde_json escapes. The golden bytes live in these tests and the Rust twin. The tests
//    read the raw `metric_samples.tags` column, so they check the bytes on disk
//    and not what the decoder returns. D1 checks that the older Swift form still
//    decodes to the same map.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
// SQLCipher: the raw reads and the raw seed statements go through the C API on
// the same vendored engine PersistenceKitSQLite links (see Package.swift).
import SQLCipher
@testable import ObserverSink

// MARK: - Shared helpers

/// Failures in the raw-access helpers below. Scoped to this file.
private enum ObserverSinkSeedTestError: Error {
    case rawAccess(String)
    case badHex(String)
    case unexpectedRows(String)
}

/// Create a fresh temporary SQLite URL for each test.
private func makeTempURL() -> URL {
    let tmp = FileManager.default.temporaryDirectory
        .appendingPathComponent("observer-sink-seed-tag-test-\(UUID().uuidString)", isDirectory: true)
    try? FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
    return tmp.appendingPathComponent("stats.sqlite")
}

/// Records the control keys the seed hook fired for. A test reads it back to
/// prove the race window was entered; without that, a seam that never fires
/// would make the race tests pass without testing anything.
private actor SeedHookLog {
    private(set) var keys: [String] = []

    func record(_ key: String) {
        keys.append(key)
    }
}

/// Call `open()` and record a failure at the caller's location if it throws.
/// Returns whether it succeeded.
private func openRecordingFailure(
    _ store: StatsStore,
    sourceLocation: SourceLocation = #_sourceLocation
) async -> Bool {
    do {
        try await store.open()
        return true
    } catch {
        Issue.record("open() threw \(error); a lost seed race must be absorbed, not thrown",
                     sourceLocation: sourceLocation)
        return false
    }
}

/// Open a second PersistenceKit handle on the file at `url`, insert one control
/// row, and close the handle. This models a concurrent writer that lands a row
/// between the seed's fast-path read and its transaction.
private func insertControlRowFromSecondHandle(at url: URL, key: String, value: String) async throws {
    let second = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)
    ))
    do {
        // openExisting registers the declarations without running DDL. The store
        // has already applied the schema, so the version check passes.
        try await second.openExisting(schema: StatsStore.schema)
        _ = try await second.rowStore.insert(
            table: StatsStoreSchema.controlTable,
            values: [
                StatsStoreSchema.keyColumn: .text(key),
                StatsStoreSchema.controlValueColumn: .text(value),
            ]
        )
    } catch {
        await second.close()
        throw error
    }
    await second.close()
}

/// Run `body` against a raw SQLCipher connection to the file at `url`. The busy
/// timeout lets the helper wait out a brief lock instead of failing on it.
private func withRawConnection<T>(at url: URL, _ body: (OpaquePointer) throws -> T) throws -> T {
    let handle = try openGatedRawConnection(url.path)
    defer { sqlite3_close(handle) }
    sqlite3_busy_timeout(handle, 5_000)
    return try body(handle)
}

/// Execute one raw SQL statement against the file at `url`.
private func execRaw(at url: URL, sql: String) throws {
    try withRawConnection(at: url) { db in
        var errmsg: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &errmsg)
        guard rc == SQLITE_OK else {
            let msg = errmsg.map { String(cString: $0) } ?? "rc=\(rc)"
            sqlite3_free(errmsg)
            throw ObserverSinkSeedTestError.rawAccess("\(msg) — \(sql)")
        }
    }
}

/// Every `control` row as a key → value map, read through a raw connection.
private func readControlRows(at url: URL) throws -> [String: String] {
    try withRawConnection(at: url) { db in
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, "SELECT key, value FROM control", -1, &stmt, nil) == SQLITE_OK else {
            throw ObserverSinkSeedTestError.rawAccess("control query failed to prepare")
        }
        defer { sqlite3_finalize(stmt) }
        var rows: [String: String] = [:]
        var rc = sqlite3_step(stmt)
        while rc == SQLITE_ROW {
            let key = String(cString: sqlite3_column_text(stmt, 0))
            let value = String(cString: sqlite3_column_text(stmt, 1))
            rows[key] = value
            rc = sqlite3_step(stmt)
        }
        guard rc == SQLITE_DONE else {
            throw ObserverSinkSeedTestError.rawAccess("control scan stopped with rc=\(rc)")
        }
        return rows
    }
}

/// The raw bytes of the `tags` column of every `metric_samples` row, in storage
/// order. Each entry must come from a TEXT column, so a value stored as BLOB or
/// as a number fails here rather than comparing equal by accident.
private func readRawTagBytes(at url: URL) throws -> [[UInt8]] {
    try withRawConnection(at: url) { db in
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, "SELECT tags FROM metric_samples", -1, &stmt, nil) == SQLITE_OK else {
            throw ObserverSinkSeedTestError.rawAccess("metric_samples query failed to prepare")
        }
        defer { sqlite3_finalize(stmt) }
        var out: [[UInt8]] = []
        var rc = sqlite3_step(stmt)
        while rc == SQLITE_ROW {
            guard sqlite3_column_type(stmt, 0) == SQLITE_TEXT else {
                throw ObserverSinkSeedTestError.unexpectedRows("tags column is not TEXT")
            }
            let count = Int(sqlite3_column_bytes(stmt, 0))
            if count > 0, let pointer = sqlite3_column_blob(stmt, 0) {
                out.append(Array(UnsafeRawBufferPointer(start: pointer, count: count)))
            } else {
                out.append([])
            }
            rc = sqlite3_step(stmt)
        }
        guard rc == SQLITE_DONE else {
            throw ObserverSinkSeedTestError.rawAccess("metric_samples scan stopped with rc=\(rc)")
        }
        return out
    }
}

/// Decode a lowercase or uppercase hex string into bytes.
private func bytes(fromHex hex: String) throws -> [UInt8] {
    let digits = Array(hex.utf8)
    guard digits.count % 2 == 0 else { throw ObserverSinkSeedTestError.badHex(hex) }
    var out: [UInt8] = []
    out.reserveCapacity(digits.count / 2)
    var index = 0
    while index < digits.count {
        let pair = String(decoding: digits[index..<index + 2], as: UTF8.self)
        guard let byte = UInt8(pair, radix: 16) else { throw ObserverSinkSeedTestError.badHex(hex) }
        out.append(byte)
        index += 2
    }
    return out
}

/// Interpret stored bytes as UTF-8 for a readable failure message.
private func text(_ bytes: [UInt8]) -> String {
    String(decoding: bytes, as: UTF8.self)
}

// MARK: - Lost-seed race

/// Lost-seed race in `StatsStore.open()`. In each test a hook inserts one control
/// row through a second handle at the moment the seed for that key is about to
/// run. `open()` must absorb the lost race and keep the winner's value.
@Suite("Control seed survives a lost race")
struct ControlSeedRaceTests {

    @Test("R1: lost monitoring seed keeps the winner's \"1\" and leaves the source absent")
    func r1LostMonitoringSeedLeavesSourceAbsent() async throws {
        let url = makeTempURL()
        let log = SeedHookLog()
        let store = try StatsStore(url: url, seedInsertHook: { key in
            await log.record(key)
            guard key == StatsStoreSchema.monitoringKey else { return }
            try await insertControlRowFromSecondHandle(at: url, key: key, value: "1")
        })
        let opened = await openRecordingFailure(store)
        await store.close()
        guard opened else { return }

        let fired = await log.keys
        #expect(fired.contains(StatsStoreSchema.monitoringKey),
                "the seed hook must fire for the monitoring key, or the race was never entered")
        let control = try readControlRows(at: url)
        #expect(control[StatsStoreSchema.monitoringKey] == "1")
        #expect(control[StatsStoreSchema.monitoringSourceKey] == nil)
        #expect(control[StatsStoreSchema.retentionCutoffKey] == "1970-01-01T00:00:00.000Z")
        #expect(Set(control.keys) == [
            StatsStoreSchema.monitoringKey,
            StatsStoreSchema.retentionCutoffKey,
        ])
    }

    @Test("R2: lost retention_cutoff seed keeps the winner's timestamp, open() does not throw")
    func r2LostRetentionCutoffSeedKeepsWinner() async throws {
        let url = makeTempURL()
        let log = SeedHookLog()
        let winnerCutoff = "2026-01-01T00:00:00.000Z"
        let store = try StatsStore(url: url, seedInsertHook: { key in
            await log.record(key)
            guard key == StatsStoreSchema.retentionCutoffKey else { return }
            try await insertControlRowFromSecondHandle(at: url, key: key, value: winnerCutoff)
        })
        let opened = await openRecordingFailure(store)
        await store.close()
        guard opened else { return }

        let fired = await log.keys
        #expect(fired.contains(StatsStoreSchema.retentionCutoffKey),
                "the seed hook must fire for the retention_cutoff key, or the race was never entered")
        let control = try readControlRows(at: url)
        #expect(control[StatsStoreSchema.retentionCutoffKey] == winnerCutoff)
        #expect(control[StatsStoreSchema.monitoringKey] == "1")
        #expect(control[StatsStoreSchema.monitoringSourceKey] == "default")
    }

    @Test("R3: lost monitoring seed keeps the winner's \"0\" and leaves the source absent")
    func r3LostMonitoringSeedKeepsWinnerOffAndLeavesSourceAbsent() async throws {
        let url = makeTempURL()
        let log = SeedHookLog()
        let store = try StatsStore(url: url, seedInsertHook: { key in
            await log.record(key)
            guard key == StatsStoreSchema.monitoringKey else { return }
            try await insertControlRowFromSecondHandle(at: url, key: key, value: "0")
        })
        let opened = await openRecordingFailure(store)
        await store.close()
        guard opened else { return }

        let fired = await log.keys
        #expect(fired.contains(StatsStoreSchema.monitoringKey),
                "the seed hook must fire for the monitoring key, or the race was never entered")
        let control = try readControlRows(at: url)
        #expect(control[StatsStoreSchema.monitoringKey] == "0")
        #expect(control[StatsStoreSchema.monitoringSourceKey] == nil)
        #expect(control[StatsStoreSchema.retentionCutoffKey] == "1970-01-01T00:00:00.000Z")
    }
}

// MARK: - Tag JSON bytes

/// Byte-level check of the stored `tags` TEXT against OBSERVERSINK_SPEC §4.1.
/// Each vector writes one metric through `insertMetric`, closes the store, and
/// compares the raw column bytes with the golden hex. Hex is authoritative; the
/// comment above each vector shows the same bytes as text.
@Suite("Stored tag JSON matches the golden bytes")
struct TagJSONBytesTests {

    /// Write one metric with `tags` through `StatsStore`, close the store, and
    /// return the raw `tags` TEXT bytes of the single row written.
    private func storedTagBytes(for tags: [String: String]) async throws -> [UInt8] {
        let url = makeTempURL()
        let store = try StatsStore(url: url)
        try await store.open()
        try await store.insertMetric(name: "tags.golden", value: 0.0, tags: tags,
                                     ts: 1_000_000.0, dropboxID: "golden")
        await store.close()
        let rows = try readRawTagBytes(at: url)
        guard rows.count == 1 else {
            throw ObserverSinkSeedTestError.unexpectedRows("expected 1 metric row, found \(rows.count)")
        }
        return rows[0]
    }

    /// Assert that the stored `tags` bytes for `tags` equal the bytes in `expectedHex`.
    private func expectStoredTags(
        _ tags: [String: String],
        equalsHex expectedHex: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let expected = try bytes(fromHex: expectedHex)
        let actual = try await storedTagBytes(for: tags)
        #expect(actual == expected,
                "stored tags \(text(actual)) do not match golden \(text(expected))",
                sourceLocation: sourceLocation)
    }

    // V1: empty map is the two-byte object.
    // Text: {}
    @Test("V1: empty tag map is stored as {}")
    func v1EmptyTagMap() async throws {
        try await expectStoredTags([:], equalsHex: "7b7d")
    }

    // V2: `/` is not escaped; keys already in bytewise order.
    // Text: {"path":"a/b/c","route":"/api/v1/"}
    @Test("V2: slashes are not escaped in tag values")
    func v2SlashesNotEscaped() async throws {
        try await expectStoredTags(
            ["path": "a/b/c", "route": "/api/v1/"],
            equalsHex: "7b2270617468223a22612f622f63222c22726f757465223a222f6170692f76312f227d"
        )
    }

    // V3: uppercase keys sort before lowercase keys (0x41 < 0x61).
    // Text: {"A":"4","B":"2","a":"3","b":"1"}
    @Test("V3: keys sort in bytewise order, uppercase before lowercase")
    func v3BytewiseKeyOrderCase() async throws {
        try await expectStoredTags(
            ["b": "1", "B": "2", "a": "3", "A": "4"],
            equalsHex: "7b2241223a2234222c2242223a2232222c2261223a2233222c2262223a2231227d"
        )
    }

    // V4: bytewise order is not numeric or natural order. "10" < "9" and "item10" < "item2".
    // Text: {"10":"y","9":"x","item10":"q","item2":"p"}
    @Test("V4: keys sort bytewise, not numerically")
    func v4BytewiseNotNumericOrder() async throws {
        try await expectStoredTags(
            ["9": "x", "10": "y", "item2": "p", "item10": "q"],
            equalsHex: "7b223130223a2279222c2239223a2278222c226974656d3130223a2271222c226974656d32223a2270227d"
        )
    }

    // V5: non-ASCII keys emitted as raw UTF-8, sorted by UTF-8 bytes. U+FF61 (ef bd a1)
    // sorts before U+1F600 (f0 9f 98 80), which UTF-16 order would reverse.
    // Text: {"café":"über","z":"2","é":"1","日本":"3","｡":"5","😀":"4"}
    @Test("V5: non-ASCII keys sort by UTF-8 bytes and are emitted raw")
    func v5NonASCIIUTF8Order() async throws {
        try await expectStoredTags(
            [
                "\u{e9}": "1",
                "z": "2",
                "\u{65e5}\u{672c}": "3",
                "\u{1f600}": "4",
                "\u{ff61}": "5",
                "caf\u{e9}": "\u{fc}ber",
            ],
            equalsHex: "7b22636166c3a9223a22c3bc626572222c227a223a2232222c22c3a9223a2231222c22e697a5e69cac223a2233222c22efbda1223a2235222c22f09f9880223a2234227d"
        )
    }

    // V6: escape set matches serde_json. Quote, backslash, \n \t \r \b \f are
    // named escapes; other control characters use \u00xx in lowercase hex; DEL
    // (U+007F) is emitted raw. The empty key sorts first and `sl/key` sorts last.
    // Text: {"":"","bs":"a\\b","ctl":"\n\t\r\b\f\u0001\u001f","del":"<DEL>","q":"say \"hi\"","sl/key":"/"}
    @Test("V6: control characters, quotes, backslashes, and DEL use the serde_json escape set")
    func v6EscapeSet() async throws {
        try await expectStoredTags(
            [
                "q": "say \"hi\"",
                "bs": "a\\b",
                "ctl": "\n\t\r\u{8}\u{c}\u{1}\u{1f}",
                "del": "\u{7f}",
                "sl/key": "/",
                "": "",
            ],
            equalsHex: "7b22223a22222c226273223a22615c5c62222c2263746c223a225c6e5c745c725c625c665c75303030315c7530303166222c2264656c223a227f222c2271223a22736179205c2268695c22222c22736c2f6b6579223a222f227d"
        )
    }

    // D1: rows written by the older Swift encoder carry escaped slashes and a
    // different key order. The decoder must still return the same map.
    // Stored text: {"route":"\/api\/v1\/","A":"4","a":"3"}
    @Test("D1: the older Swift tag form (escaped slashes, other key order) still decodes")
    func d1OldSwiftFormStillDecodes() async throws {
        let url = makeTempURL()
        let store = try StatsStore(url: url)
        try await store.open()
        try await store.insertMetric(name: "tags.legacy", value: 0.0, tags: [:],
                                     ts: 1_000_000.0, dropboxID: "legacy")
        await store.close()

        // Rewrite the stored tags to the old Swift form, as an estate written by
        // the earlier encoder holds it.
        try execRaw(at: url, sql: #"UPDATE metric_samples SET tags = '{"route":"\/api\/v1\/","A":"4","a":"3"}'"#)

        let reopened = try StatsStore(url: url)
        try await reopened.open()
        let rows = try await reopened.queryMetrics()
        await reopened.close()

        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(row.tags == ["route": "/api/v1/", "A": "4", "a": "3"])
    }
}
