// StatsStoreReadFailureTests.swift
//
// A StatsStore read that fails must not vanish. Where the
// caller's type forces a fallback (the governor's non-throwing closures,
// `MonitoringControl.read() -> Bool?`), the fallback value is kept and the
// error goes to an injected `StatsStoreReadFailureReport`, which defaults to
// stderr. Five read sites are covered, each with a failure vector and a
// success vector:
//
//   - `EstateHost.topologySnapshotReader`   fallback nil
//   - `EstateHost.topologyFingerprintLoader` fallback nil
//   - `EstateHost.topologySnapshotLoader`    fallback nil
//   - `EstateHost.topologyGate`              fallback true (fail open, SPEC §12.2)
//   - `AriaResident.StatsStoreMonitoringControl.read()` fallback nil
//
// `AriaResident.wireManagerTelemetry`, which has no fallback, drives the
// process-wide Intellectus gate and is tested in the integration target's
// StatsStoreReadFailureIntegrationTests.swift.
//
// A read is made to fail by dropping the table it reads through a second,
// raw SQLite connection to the same file. Each failure test first reads the
// store directly and requires that read to throw, so the vector proves the
// site saw a real error, and the report must contain that error's text.

import Foundation
import Testing
import SQLite3
import Synchronization
import IntellectusLib
import ObserverSink
import PersistenceKitSQLite
@testable import AriaResident

@Suite("StatsStore read failures are reported, not swallowed", .scratchDirectory)
struct StatsStoreReadFailureTests {

    private static let estate = UUID(uuidString: "6BA7B810-9DAD-11D1-80B4-00C04FD430C8")!

    // MARK: - Topology snapshot reader

    // K-773: no Rust twin. Rust has no snapshot reader with an injected reporter:
    // `get_graph_snapshot` (rust/src/http_server/get_graph_snapshot.rs) reads the store inline for
    // GET /api/graph and writes a failed read to stderr.
    @Test func snapshotReaderReportsAFailedReadOnceAndReturnsNil() async throws {
        let (store, url) = try await openStore()
        try await withClosing(store) {
            try dropTable(StatsStoreSchema.topologySnapshotsTable, at: url)
            let error = try await requireThrows {
                _ = try await store.latestTopologySnapshot(estate: Self.estate.uuidString)
            }
            let reports = ReportCollector()
            let reader = EstateHost.topologySnapshotReader(
                store: store, estate: Self.estate, report: reports.report)
            #expect(await reader(nil) == nil)
            reports.expectOneReport(containing: error)
        }
    }

    // K-773: no Rust twin, for the reason above.
    @Test func snapshotReaderReturnsTheSnapshotAndReportsNothing() async throws {
        let (store, _) = try await openStore()
        try await withClosing(store) {
            let payload = try await writeSnapshot(to: store, fingerprint: "fp-reader")
            let reports = ReportCollector()
            let reader = EstateHost.topologySnapshotReader(
                store: store, estate: Self.estate, report: reports.report)
            #expect(await reader(nil) == payload)
            #expect(reports.messages.isEmpty)
        }
    }

    // MARK: - Topology fingerprint loader

    @Test func fingerprintLoaderReportsAFailedReadOnceAndReturnsNil() async throws {
        let (store, url) = try await openStore()
        try await withClosing(store) {
            try dropTable(StatsStoreSchema.topologySnapshotsTable, at: url)
            let error = try await requireThrows {
                _ = try await store.loadTopologyFingerprint(estate: Self.estate.uuidString)
            }
            let reports = ReportCollector()
            let loader = EstateHost.topologyFingerprintLoader(
                store: store, estate: Self.estate, report: reports.report)
            #expect(await loader() == nil)
            reports.expectOneReport(containing: error)
        }
    }

    @Test func fingerprintLoaderReturnsTheFingerprintAndReportsNothing() async throws {
        let (store, _) = try await openStore()
        try await withClosing(store) {
            _ = try await writeSnapshot(to: store, fingerprint: "fp-loader")
            let reports = ReportCollector()
            let loader = EstateHost.topologyFingerprintLoader(
                store: store, estate: Self.estate, report: reports.report)
            #expect(await loader() == "fp-loader")
            #expect(reports.messages.isEmpty)
        }
    }

    // MARK: - Topology snapshot loader

    @Test func snapshotLoaderReportsAFailedReadOnceAndReturnsNil() async throws {
        let (store, url) = try await openStore()
        try await withClosing(store) {
            try dropTable(StatsStoreSchema.topologySnapshotsTable, at: url)
            let error = try await requireThrows {
                _ = try await store.latestTopologySnapshot(estate: Self.estate.uuidString)
            }
            let reports = ReportCollector()
            let loader = EstateHost.topologySnapshotLoader(
                store: store, estate: Self.estate, report: reports.report)
            #expect(await loader() == nil)
            reports.expectOneReport(containing: error)
        }
    }

    @Test func snapshotLoaderReturnsTheSnapshotAndReportsNothing() async throws {
        let (store, _) = try await openStore()
        try await withClosing(store) {
            let payload = try await writeSnapshot(to: store, fingerprint: "fp-snapshot")
            let reports = ReportCollector()
            let loader = EstateHost.topologySnapshotLoader(
                store: store, estate: Self.estate, report: reports.report)
            #expect(await loader() == payload)
            #expect(reports.messages.isEmpty)
        }
    }

    // MARK: - Topology gate

    @Test func topologyGateReportsAFailedReadOnceAndFailsOpen() async throws {
        let (store, url) = try await openStore()
        try await withClosing(store) {
            try dropTable(StatsStoreSchema.controlTable, at: url)
            let error = try await requireThrows {
                _ = try await store.isMonitoringEnabled()
            }
            let reports = ReportCollector()
            let gate = EstateHost.topologyGate(store: store, report: reports.report)
            #expect(await gate() == true)
            reports.expectOneReport(containing: error)
        }
    }

    @Test func topologyGateReadsTheLiveFlagAndReportsNothing() async throws {
        let (store, _) = try await openStore()
        try await withClosing(store) {
            // Off, so the real value differs from the fail-open fallback.
            try await store.setMonitoringEnabled(false)
            let reports = ReportCollector()
            let gate = EstateHost.topologyGate(store: store, report: reports.report)
            #expect(await gate() == false)
            #expect(reports.messages.isEmpty)
        }
    }

    // MARK: - Monitoring control read

    @Test func monitoringReadReportsAFailedReadOnceAndReturnsNil() async throws {
        let (store, url) = try await openStore()
        try await withClosing(store) {
            try dropTable(StatsStoreSchema.controlTable, at: url)
            let error = try await requireThrows {
                _ = try await store.isMonitoringEnabled()
            }
            let reports = ReportCollector()
            let control = AriaResident.StatsStoreMonitoringControl(
                store: store, report: reports.report)
            #expect(await control.read() == nil)
            reports.expectOneReport(containing: error)
        }
    }

    @Test func monitoringReadReturnsTheFlagAndReportsNothing() async throws {
        let (store, _) = try await openStore()
        try await withClosing(store) {
            try await store.setMonitoringEnabled(false)
            let reports = ReportCollector()
            let control = AriaResident.StatsStoreMonitoringControl(
                store: store, report: reports.report)
            #expect(await control.read() == false)
            #expect(reports.messages.isEmpty)
        }
    }

    // MARK: - Harness

    /// A fresh, opened file-backed store in the test's scratch directory.
    private func openStore() async throws -> (StatsStore, URL) {
        let url = ScratchDirectory.active.appendingPathComponent("stats.sqlite")
        let store = try StatsStore(url: url)
        try await store.open()
        return (store, url)
    }

    /// Runs `body`, then closes `store` whether `body` returned or threw.
    private func withClosing(
        _ store: StatsStore, _ body: () async throws -> Void
    ) async throws {
        do {
            try await body()
        } catch {
            await store.close()
            throw error
        }
        await store.close()
    }

    /// Writes one snapshot under the canonical (uppercase) estate key and
    /// returns its payload.
    private func writeSnapshot(to store: StatsStore, fingerprint: String) async throws -> Data {
        let payload = Data(#"{"structurePending":false,"nodes":[]}"#.utf8)
        try await store.writeTopologySnapshot(
            estate: "6BA7B810-9DAD-11D1-80B4-00C04FD430C8",
            generatedAt: Date(timeIntervalSince1970: 1_700_000_000),
            payload: payload, fingerprint: fingerprint)
        return payload
    }

    /// Requires `body` to throw and returns the error, so a failure vector
    /// only counts when the store read really fails.
    private func requireThrows(
        _ body: () async throws -> Void
    ) async throws -> any Error {
        do {
            try await body()
        } catch {
            return error
        }
        Issue.record("the direct store read did not throw after the table was dropped")
        throw HarnessError("precondition: store read did not fail")
    }

    /// Drops `table` through a second SQLite connection to the store's file, so
    /// the store's next read of it fails with "no such table".
    private func dropTable(_ table: String, at url: URL) throws {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK else {
            let message = db.map { String(cString: sqlite3_errmsg($0)) } ?? "open failed"
            sqlite3_close(db)
            throw HarnessError("open \(url.path): \(message)")
        }
        defer { sqlite3_close(db) }
        sqlite3_busy_timeout(db, 5_000)
        var errorText: UnsafeMutablePointer<CChar>?
        guard sqlite3_exec(db, "DROP TABLE \(table)", nil, nil, &errorText) == SQLITE_OK else {
            let message = errorText.map { String(cString: $0) } ?? "unknown"
            sqlite3_free(errorText)
            throw HarnessError("DROP TABLE \(table): \(message)")
        }
    }
}

/// Collects every message passed to a `StatsStoreReadFailureReport`. The
/// report closure is `@Sendable` and may run on any task, so the list sits
/// behind a `Mutex`.
private final class ReportCollector: Sendable {
    private let store = Mutex<[String]>([])

    /// The reporter to inject.
    var report: StatsStoreReadFailureReport {
        // Captures the collector, not the Mutex: a Mutex is non-copyable.
        { [self] message in self.store.withLock { $0.append(message) } }
    }

    /// Every message reported so far, in order.
    var messages: [String] {
        store.withLock { $0 }
    }

    /// Expects exactly one report, carrying the text of `error`.
    func expectOneReport(
        containing error: any Error, sourceLocation: SourceLocation = #_sourceLocation
    ) {
        let messages = self.messages
        #expect(messages.count == 1, "reports: \(messages)", sourceLocation: sourceLocation)
        let description = String(describing: error)
        #expect(!description.isEmpty, sourceLocation: sourceLocation)
        #expect(
            messages.first?.contains(description) == true,
            "report \(messages) lacks the error text \(description)",
            sourceLocation: sourceLocation)
    }
}

/// A harness setup failure, distinct from the behaviour under test.
private struct HarnessError: Error, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}
