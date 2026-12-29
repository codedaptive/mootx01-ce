// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// MootManagerTests.swift
//
// The whole pipeline proven on real data through the manager and a real
// ObserverSink consumer.
//
// End-to-end integration test:
//   manager sets monitoring ON → consumer report(...)s a metric + event →
//   rows land in the store → retention with a cutoff rolls off old rows but
//   keeps new → manager sets monitoring OFF → consumer emission stops.
//
// The focused tests on a started manager's store sit one suite per file beside
// this one and share MootManagerTestsHelpers.swift: the monitoring switch,
// retention and its persisted override, the status surface grouping, the
// estates queue stats and CLI dispatch. Config resolution against a scratch
// config directory is in ManagerConfigTests.swift and the store directory's
// permissions in MootManagerStoreSecurityTests.swift. The CLI parser and
// not-started tests, which open no store, are in the unit target's
// MootManagerTests.swift.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - End-to-end integration

// This test installs a process-global Intellectus sink, enables telemetry and
// asserts exact event counts, so its whole body holds intellectusTestMutex
// exclusively. Admin-plane tests take the same lock shared: they may emit GLK
// telemetry concurrently with each other, but cannot contribute foreign samples
// during this test's enabled window. Only the exclusive helper resets the global
// gate and sink. .serialized alone cannot exclude tests in other suites.
struct MootManagerIntegrationTests {

    @Test("End-to-end: monitoring ON → emit → land → retention → monitoring OFF → silent")
    func endToEndPipeline() async throws {
        try await withIntellectusLock { () async throws -> Void in
        // Window is small so the cutoff math is easy to reason about in the test.
        let manager = try await mootManagerMakeStartedManager(retentionWindow: 1000)
        defer { Task { await manager.stop() } }

        // The consumer installs a PersistenceStatsSink against the MANAGER's store
        // and drives Intellectus.setEnabled from the flag — exactly the consumer
        // side.
        let store = try await manager.statsStore()
        let dropboxID = "test-consumer-e2e"
        let estateID = "estate-e2e-1"
        let sink = PersistenceStatsSink(store: store, dropboxID: dropboxID)
        Intellectus.install(sink: sink)
        defer { Intellectus.setEnabled(false) }

        // STEP 1: manager sets monitoring ON. The consumer reads the flag and
        // enables its own IntellectusLib gate.
        try await manager.setMonitoring(true)
        Intellectus.setEnabled(try await manager.isMonitoring())
        #expect(Intellectus.isEnabled == true as Bool)

        // STEP 2: consumer reports a metric + an event (ts well after any cutoff
        // for the small window so they survive retention as the "new" rows).
        let newTs: Double = 10_000.0
        Intellectus.report(.metric(
            name: "e2e.metric", value: 1.0, tags: ["kit": "Test"], ts: newTs
        ))
        Intellectus.report(.event(
            kind: .capture, nounType: 3, rowID: UUID().uuidString,
            estate: estateID, ts: newTs
        ))

        // STEP 3: rows land in the store. The sink dispatches async I/O; poll.
        // The manager's background autonomic-governor duties emit telemetry
        // through the same global Intellectus sink (stamped with this dropbox),
        // so total metric counts are non-deterministic. Scope every metric
        // assertion to this test's own `e2e.*` rows. The governor emits no
        // events, so event counts stay exact.
        try await waitForCounts(store: store, dropboxID: dropboxID, metrics: 1, events: 1,
                                metricPrefix: "e2e.")
        let metricsAfterEmit = try await store.queryMetrics(dropboxID: dropboxID)
            .filter { $0.name.hasPrefix("e2e.") }
        let eventsAfterEmit = try await store.queryEvents(dropboxID: dropboxID)
        #expect(metricsAfterEmit.count == 1 as Int)
        #expect(eventsAfterEmit.count == 1 as Int)

        // Seed an OLD row directly (bypassing the sink, to control ts precisely)
        // so retention has something to roll off.
        try await store.insertMetric(name: "e2e.old", value: 9.0, tags: [:],
                                     ts: 100.0, dropboxID: dropboxID)
        try await store.insertEvent(kind: "think", nounType: 1, rowID: UUID().uuidString,
                                    estate: estateID, ts: 100.0, dropboxID: dropboxID)
        #expect(try await store.queryMetrics(dropboxID: dropboxID)
            .filter { $0.name.hasPrefix("e2e.") }.count == 2 as Int)
        #expect(try await store.queryEvents(dropboxID: dropboxID).count == 2 as Int)

        // STEP 4: retention. now = 5000, window = 1000 → cutoff = 4000.
        // Old rows (ts=100) roll off; new rows (ts=10000) survive.
        let now = Date(timeIntervalSince1970: 5000.0)
        let deleted = try await manager.runRetention(now: now)
        #expect(deleted == 2 as Int, "Expected the two ts=100 rows rolled off")

        let metricsAfterRetention = try await store.queryMetrics(dropboxID: dropboxID)
            .filter { $0.name.hasPrefix("e2e.") }
        let eventsAfterRetention = try await store.queryEvents(dropboxID: dropboxID)
        #expect(metricsAfterRetention.count == 1 as Int, "new metric kept")
        #expect(eventsAfterRetention.count == 1 as Int, "new event kept")
        #expect(metricsAfterRetention.first?.name == "e2e.metric" as String)

        // STEP 5: manager sets monitoring OFF. Consumer emission stops — even
        // with Intellectus still enabled, the sink reads the flag and discards.
        try await manager.setMonitoring(false)
        // Intellectus stays enabled to prove the STORE-level flag is the gate.
        Intellectus.report(.metric(name: "e2e.should.not.land", value: 2.0,
                                   tags: [:], ts: 20_000.0))
        Intellectus.report(.event(kind: .capture, nounType: 5,
                                  rowID: UUID().uuidString, estate: estateID, ts: 20_000.0))

        // Give the discarded dispatch time to (not) write, then assert no growth.
        try await Task.sleep(nanoseconds: 200_000_000)
        #expect(try await store.queryMetrics(dropboxID: dropboxID)
            .filter { $0.name.hasPrefix("e2e.") }.count == 1 as Int,
                "no new metric after monitoring OFF")
        #expect(try await store.queryEvents(dropboxID: dropboxID).count == 1,
                "no new event after monitoring OFF")
        }  // withIntellectusLock
    }

    /// Poll the store until the dropbox has at least the expected counts, or
    /// the deadline passes. PersistenceStatsSink dispatches inserts to async
    /// Tasks, so we must wait for them rather than assume synchronous writes.
    private func waitForCounts(
        store: StatsStore,
        dropboxID: String,
        metrics: Int,
        events: Int,
        // When set, only metrics whose name starts with this prefix are counted —
        // lets a test ignore unrelated telemetry (e.g. the manager's background
        // governor duties) landing in the same store. Events are unaffected.
        metricPrefix: String? = nil,
        timeoutMS: Int = 2000
    ) async throws {
        let deadline = Date().addingTimeInterval(Double(timeoutMS) / 1000.0)
        while Date() < deadline {
            let allMetrics = try await store.queryMetrics(dropboxID: dropboxID)
            let m = metricPrefix.map { p in allMetrics.filter { $0.name.hasPrefix(p) }.count }
                ?? allMetrics.count
            let e = try await store.queryEvents(dropboxID: dropboxID).count
            if m >= metrics && e >= events { return }
            try await Task.sleep(nanoseconds: 25_000_000)   // 25 ms
        }
    }
}
