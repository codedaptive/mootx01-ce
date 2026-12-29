// ObserverForwardTests.swift
//
// Force-test for the resident observer program at the AriaResident composition
// layer: an enabled observer records in its window and persists to the store.
// The window and gate tests are in ObserverWindowTests.swift.
//
// The enable decision (env ARIA_MCP_OBSERVER OR store flag) is pure and is
// tested in the unit target's ObserverTests.swift.
//
// These tests install and enable the process-wide Intellectus global, so a
// sample from any suite running beside them reaches the observer's window:
// they live in the integration group. Cross-suite isolation is provided by
// `intellectusGlobalGate.withLock`, which gates each test body against
// concurrent global state access.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
@testable import AriaResident

// MARK: - Window forwards to durable store (window + persistence in one sink)

@Suite("Observer — window forwards to store", .serialized, .scratchDirectory)
struct ObserverForwardTests {

    private func makeTempStoreURL() -> URL {
        let tmp = ScratchDirectory.active
            .appendingPathComponent("observertest-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp.appendingPathComponent("stats.sqlite")
    }

    @Test("FORCE: enabled observer records in window AND persists to the store")
    func recordsAndPersists() async throws {
        try await intellectusGlobalGate.withLock {
            let store = try StatsStore(url: makeTempStoreURL())
            try await store.open()
            try await store.setMonitoringEnabled(true)
            let observer = Observer(forward: PersistenceStatsSink(store: store, dropboxID: "obs-test"))
            observer.install()
            observer.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
                Task { await store.close() }
            }

            let name = "obs.forward.\(UUID().uuidString.prefix(8))"
            Intellectus.report(.metric(name: name, value: 7.0, tags: [:], ts: 1_700_000_200.0))

            // In-process window is immediate. Filter to this test's unique
            // marker so a stray concurrent sample in the shared window cannot
            // break the count.
            let mine = observer.window.snapshot().filter { metricName($0) == name }
            #expect(mine.count == 1)

            // Durable store write is async (PersistenceStatsSink dispatches a Task).
            try await Task.sleep(nanoseconds: 200_000_000)
            let rows = try await store.queryMetricsByNames([name])
            #expect(rows.count == 1, "forwarded sample must persist to the store")
            #expect(rows.first?.value == 7.0)
        }
    }
}
