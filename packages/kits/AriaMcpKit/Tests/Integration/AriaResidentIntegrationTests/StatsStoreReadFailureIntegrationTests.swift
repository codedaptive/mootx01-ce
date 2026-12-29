// StatsStoreReadFailureIntegrationTests.swift
//
// A StatsStore read that fails must not vanish. This file
// covers `AriaResident.wireManagerTelemetry`, which has no fallback: a flag it
// cannot read means no wiring and nothing installed. The test installs and
// enables the process-wide Intellectus gate, so it lives in the integration
// group; the read sites with a fallback are tested in the unit target's
// StatsStoreReadFailureTests.swift.
//
// A read is made to fail by dropping the table it reads through a second,
// raw SQLite connection to the same file. The test first reads the store
// directly and requires that read to throw, so the vector proves the site saw
// a real error.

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

    // MARK: - Telemetry wiring

    /// SPEC §11.6: an opened store whose monitoring flag cannot be read is not
    /// wired. The wiring returns nil and installs nothing, so the sink that was
    /// installed before the call still receives every sample. The env opt-in is
    /// on, so a wiring that defaulted the unread flag and carried on would also
    /// turn the gate on.
    // K-773: no twin by name. Rust's counterpart is
    // `stats_store_read_failure_flag_for_wiring_is_err_with_the_error_text`
    // (rust/src/runtime/stats_store_read_failure_wiring_tests.rs), which tests the flag read `run_mounted` gates its
    // wiring on (`monitoring_flag_for_wiring`) rather than the wiring end to end.
    @Test func telemetryWiringInstallsNothingWhenTheFlagCannotBeRead() async throws {
        try await intellectusGlobalGate.withLock {
            let (store, url) = try await openStore()
            try await withClosing(store) {
                try dropTable(StatsStoreSchema.controlTable, at: url)
                _ = try await requireThrows {
                    _ = try await store.isMonitoringEnabled()
                }
                let installed = SampleCapture()
                Intellectus.install(sink: installed)
                Intellectus.setEnabled(false)
                defer {
                    Intellectus.setEnabled(false)
                    Intellectus.install(sink: NoOpSink.shared)
                }

                let wiring = await AriaResident.wireManagerTelemetry(
                    store: store, storePath: url.path, env: ["ARIA_MCP_OBSERVER": "1"])

                #expect(wiring == nil)
                #expect(Intellectus.isEnabled == false, "the gate was turned on")
                // Probe the global sink: a sample reported with the gate on must
                // land in the sink installed before the wiring ran.
                Intellectus.setEnabled(true)
                Intellectus.report(.metric(
                    name: "statsstore.readfailure.probe", value: 1, tags: [:], ts: 1_700_000_000))
                #expect(installed.names == ["statsstore.readfailure.probe"],
                        "the wiring replaced the installed sink")
            }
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

/// Records the name of every metric it receives while installed as the global
/// Intellectus sink.
private final class SampleCapture: StatsSink, Sendable {
    private let received = Mutex<[String]>([])

    func receive(_ sample: StatSample) {
        if case .metric(let name, _, _, _) = sample {
            received.withLock { $0.append(name) }
        }
    }

    /// Every metric name received so far, in order.
    var names: [String] { received.withLock { $0 } }
}

/// A harness setup failure, distinct from the behaviour under test.
private struct HarnessError: Error, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}
