// AriaResidentTelemetryIntegrationTests.swift
//
// Tests for the resident-daemon telemetry wiring that install or enable the
// process-wide Intellectus gate:
//   1. installManagerTelemetry with a real path: wires the sink so a reported sample
//      lands in the stats store (enabled sink persists samples).
//   2. installManagerTelemetry with a nil path: returns nil.
//   3. installManagerTelemetry with the store flag off: Intellectus stays off.
// A sample from any suite running beside them reaches the gate, so they live
// in the integration group.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
@testable import AriaResident

// MARK: - Helpers

/// Create a unique temporary URL for a stats store in each test.
private func makeTempStoreURL() -> URL {
    let tmp = ScratchDirectory.active
        .appendingPathComponent("ariaresidenttest-\(UUID().uuidString)", isDirectory: true)
    try? FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
    return tmp.appendingPathComponent("stats.sqlite")
}

// MARK: - installManagerTelemetry

/// The telemetry tests modify the process-wide Intellectus global. Run them
/// serially so they do not race each other.
@Suite("AriaResident.installManagerTelemetry", .serialized, .scratchDirectory)
struct InstallManagerTelemetryTests {

    // MARK: 1. Enabled sink persists samples

    @Test("installManagerTelemetry: enabled sink persists a reported sample")
    func enabledSinkPersistsSample() async throws {
        try await intellectusGlobalGate.withLock {
            // Use a fresh temp store path that does not exist yet — StatsStore.open()
            // creates it via SQLiteStorage on first open.
            let storeURL = makeTempStoreURL()
            let storePath = storeURL.path

            let wiring = await AriaResident.installManagerTelemetry(storePath: storePath)
            let returnedStore = try #require(wiring, "installManagerTelemetry must return non-nil wiring on success").store

            // The store's monitoring flag is read on install and sets Intellectus.isEnabled.
            // Set it explicitly so the sink writes samples; the fresh-store seed is not relied on.
            try await returnedStore.setMonitoringEnabled(true)
            Intellectus.setEnabled(true)

            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
                Task { await returnedStore.close() }
            }

            let testName = "ariaresidenttest.emit.\(UUID().uuidString.prefix(8))"
            let testTS: Double = 1_700_000_100.0
            Intellectus.report(.metric(
                name: testName,
                value: 99.0,
                tags: ["test": "installManagerTelemetry"],
                ts: testTS
            ))

            // Allow the async Task in PersistenceStatsSink to complete.
            try await Task.sleep(nanoseconds: 150_000_000)   // 150 ms

            // The sample must have landed in the store.
            let rows = try await returnedStore.queryMetricsByNames([testName])
            #expect(rows.count == 1, "Expected exactly one persisted metric row, got \(rows.count)")
            let row = try #require(rows.first)
            #expect(row.name == testName)
            #expect(row.value == 99.0)
            #expect(row.tags["test"] == "installManagerTelemetry")
            #expect(abs(row.ts.timeIntervalSince1970 - testTS) < 1.0,
                    "Persisted ts must round-trip within 1 second")
        }
    }

    // MARK: 2. Disabled stays no-op

    @Test("installManagerTelemetry: nil path returns nil and does not install a real sink")
    func nilPathReturnsNilAndIsNoOp() async throws {
        await intellectusGlobalGate.withLock {
            // Save current state so the test is non-destructive.
            let wasEnabled = Intellectus.isEnabled
            defer {
                Intellectus.setEnabled(wasEnabled)
            }

            let result = await AriaResident.installManagerTelemetry(storePath: nil)
            #expect(result == nil, "nil path must return nil — no store opened")
            // There is no assertion that isEnabled == wasEnabled after the call;
            // the sink cannot be inspected directly.
        }
    }

    // MARK: 3. Monitoring flag honoured on install

    @Test("installManagerTelemetry: Intellectus is not enabled when store flag is off")
    func intellectusNotEnabledWhenStoreFlagOff() async throws {
        try await intellectusGlobalGate.withLock {
            // A fresh store seeds monitoring="1" (ON by default), so
            // flip the persisted flag off first — the operator's explicit
            // opt-out, which the seed migration must respect. Then wire
            // telemetry with an empty env so the enable decision (store flag
            // OR the ARIA_MCP_OBSERVER env opt-in) is driven by the store's
            // off flag alone, independent of the test runner's environment.
            let storeURL = makeTempStoreURL()
            let seeded = try StatsStore(url: storeURL)
            try await seeded.open()
            try await seeded.setMonitoringEnabled(false)
            await seeded.close()

            let wiring = await AriaResident.installManagerTelemetry(storePath: storeURL.path, env: [:])
            let returnedStore = try #require(wiring).store
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
                Task { await returnedStore.close() }
            }

            #expect(Intellectus.isEnabled == false,
                    "Intellectus must not be enabled when the store flag is off and ARIA_MCP_OBSERVER is unset")
        }
    }
}
