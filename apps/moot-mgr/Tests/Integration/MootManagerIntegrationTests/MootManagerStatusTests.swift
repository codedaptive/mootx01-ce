// MootManagerStatusTests.swift
//
// The status surface: grouping, recent events, health and the event limit.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Status surface

struct MootManagerStatusTests {

    @Test("status groups by dropbox and by estate, lists recent events, reports health")
    func statusGrouping() async throws {
        let manager = try await mootManagerMakeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        // The store seeds monitoring ON by default; this test verifies the
        // monitoring-OFF render path, so explicitly disable it.
        try await manager.setMonitoring(false)

        // Two dropboxes, two estates.
        try await store.insertMetric(name: "m1", value: 1, tags: [:], ts: 100, dropboxID: "a")
        try await store.insertMetric(name: "m2", value: 1, tags: [:], ts: 101, dropboxID: "a")
        try await store.insertMetric(name: "m3", value: 1, tags: [:], ts: 102, dropboxID: "b")
        try await store.insertEvent(kind: "capture", nounType: 1, rowID: UUID().uuidString,
                                    estate: "estate-x", ts: 200, dropboxID: "a")
        try await store.insertEvent(kind: "think", nounType: 2, rowID: UUID().uuidString,
                                    estate: "estate-y", ts: 300, dropboxID: "b")

        let report = try await manager.status(now: Date(timeIntervalSince1970: 9999))

        #expect(report.totalMetrics == 3 as Int)
        #expect(report.totalEvents == 2 as Int)

        // By-dropbox (sorted: a, b).
        #expect(report.byDropbox.count == 2 as Int)
        #expect(report.byDropbox[0].key == "a" as String)
        #expect(report.byDropbox[0].metricCount == 2 as Int)
        #expect(report.byDropbox[0].eventCount == 1 as Int)
        #expect(report.byDropbox[1].key == "b" as String)
        #expect(report.byDropbox[1].metricCount == 1 as Int)
        #expect(report.byDropbox[1].eventCount == 1 as Int)

        // By-estate (events only; sorted: estate-x, estate-y).
        #expect(report.byEstate.count == 2 as Int)
        #expect(report.byEstate[0].key == "estate-x" as String)
        #expect(report.byEstate[0].eventCount == 1 as Int)
        #expect(report.byEstate[1].key == "estate-y" as String)
        #expect(report.byEstate[1].eventCount == 1 as Int)

        // Recent events newest-first: ts=300 (think) before ts=200 (capture).
        #expect(report.recentEvents.count == 2 as Int)
        #expect(report.recentEvents[0].kind == "think" as String)
        #expect(report.recentEvents[1].kind == "capture" as String)

        // Store health: SQLite backend supplies size/pages with the injected clock.
        let health = try #require(report.storeHealth)
        #expect(health.logicalSizeBytes > 0)
        #expect(health.capturedAt == Date(timeIntervalSince1970: 9999))

        // Text render is non-empty and reflects the monitoring state.
        let text = report.renderText()
        #expect(text.contains("monitoring: OFF" as String))
        #expect(text.contains("estate-x" as String))
    }

    @Test("status reflects monitoring ON and the recent-event limit")
    func statusRespectsLimit() async throws {
        let manager = try await mootManagerMakeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()
        try await manager.setMonitoring(true)

        for i in 0..<5 {
            try await store.insertEvent(kind: "capture", nounType: i, rowID: UUID().uuidString,
                                        estate: "e", ts: Double(100 + i), dropboxID: "d")
        }
        let report = try await manager.status(now: Date(timeIntervalSince1970: 1),
                                              recentEventLimit: 3)
        #expect(report.monitoringEnabled == true)
        #expect(report.totalEvents == 5)
        #expect(report.recentEvents.count == 3, "limit caps the recent list")
        // Newest first: ts=104 nounType=4 leads.
        #expect(report.recentEvents[0].nounType == 4)
    }
}
