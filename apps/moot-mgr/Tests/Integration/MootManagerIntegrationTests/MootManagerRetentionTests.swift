// MootManagerRetentionTests.swift
//
// Retention cutoff math on a started manager's store.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Retention

struct MootManagerRetentionTests {

    @Test("runRetention computes cutoff = now - window and rolls off old rows")
    func retentionCutoffMath() async throws {
        let manager = try await mootManagerMakeStartedManager(retentionWindow: 500)
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        // now=2000, window=500 → cutoff=1500. ts<1500 rolls off.
        try await store.insertMetric(name: "old", value: 1, tags: [:], ts: 1000,
                                     dropboxID: "d")
        try await store.insertMetric(name: "keep", value: 2, tags: [:], ts: 1800,
                                     dropboxID: "d")
        let deleted = try await manager.runRetention(now: Date(timeIntervalSince1970: 2000))
        #expect(deleted == 1)
        let remaining = try await store.queryMetrics(dropboxID: "d")
        #expect(remaining.count == 1)
        #expect(remaining.first?.name == "keep")
    }
}
