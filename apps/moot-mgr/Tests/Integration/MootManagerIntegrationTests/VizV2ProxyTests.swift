// VizV2ProxyTests.swift
//
// Wire-contract tests for the graph and event payloads (moot-mgr store-read leg)
// that read a started manager's SQLite store:
//
//   EventPayload carries `drawerId` (the estate row UUID string from
//        EventRow.rowIDStr; empty string projects to nil → JSON null), from the
//        stored event row through projectEvent and eventsPayload.
//   The topology enrichment cache serves an unchanged stored snapshot's
//        enrichment identically and turns over on a new snapshot.
//
// The payload tests that build their values in memory are in the unit target's
// CommunityEnrichmentTests, EventDrawerIdTests, GraphCreatedTsTests, GraphNodeCodesTests,
// GraphPayloadSizeTests and GraphTombstonedTsTests.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Helpers

private func makeStartedManager() async throws -> MootManager {
    let manager = MootManager(config: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-vizv2"),
                                                    retentionWindow: 1000))
    try await manager.start()
    return manager
}

// MARK: - EventPayload.drawerId

struct EventDrawerIdTests {

    @Test("projectEvent round-trips the estate row UUID into drawerId")
    func drawerIdRoundTrip() async throws {
        let manager = try await makeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        let rowUUID = UUID().uuidString
        try await store.insertEvent(kind: "capture", nounType: 1, rowID: rowUUID,
                                    estate: "home", ts: 100, dropboxID: "d")

        let rows = try await store.queryEvents(dropboxID: nil)
        let row = try #require(rows.first)
        let payload = MootManager.projectEvent(row)
        #expect(payload.drawerId == rowUUID)
    }

    @Test("Empty rowIDStr projects to nil drawerId (wire null, never empty string)")
    func emptyRowIDProjectsNil() async throws {
        let manager = try await makeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        try await store.insertEvent(kind: "think", nounType: 2, rowID: "",
                                    estate: "home", ts: 100, dropboxID: "d")

        let rows = try await store.queryEvents(dropboxID: nil)
        let row = try #require(rows.first)
        let payload = MootManager.projectEvent(row)
        #expect(payload.drawerId == nil)
    }

    @Test("eventsPayload rows include drawerId end-to-end")
    func eventsPayloadCarriesDrawerId() async throws {
        let manager = try await makeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        let rowUUID = UUID().uuidString
        try await store.insertEvent(kind: "capture", nounType: 1, rowID: rowUUID,
                                    estate: "home", ts: 100, dropboxID: "d")

        let payload = try await manager.eventsPayload()
        #expect(payload.events.first?.drawerId == rowUUID)

        // The encoded envelope row carries the key on the wire.
        let obj = try jsonDict(payload)
        let events = obj["events"] as? [[String: Any]] ?? []
        let row = try #require(events.first)
        #expect((row["drawerId"] as? String) == rowUUID)
    }
}

// MARK: - Topology enrichment cache

struct TopologyEnrichmentCacheTests {

    /// Minimal valid snapshot JSON for one node + one community, with a
    /// distinguishing generatedTs so cache turnover is observable.
    private func snapshotJSON(generatedTs: String, code: String) -> Data {
        Data("""
        {"nodes":[{"id":"n1","nounType":0,"communityId":0,"centrality":1.0,
          "anomaly":false,"lastActiveTs":null,"createdTs":null,"tombstonedTs":null}],
         "edges":[],
         "structurePending":false,
         "communities":[{"id":0,"size":1,"dominantUdcCode":"\(code)"}],
         "generatedTs":"\(generatedTs)"}
        """.utf8)
    }

    @Test("Repeated polls of an unchanged snapshot serve the cached enrichment identically")
    func cacheHitServesIdenticalPayload() async throws {
        let manager = try await makeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        try await store.writeTopologySnapshot(
            estate: "estate-cache", generatedAt: Date(timeIntervalSince1970: 1_000),
            payload: snapshotJSON(generatedTs: "T1", code: "510"))

        let first = try await manager.graphPayload(now: Date(timeIntervalSince1970: 2_000))
        let second = try await manager.graphPayload(now: Date(timeIntervalSince1970: 2_005))

        // Cache hit must be invisible in the result: both calls return the same
        // generatedTs (from the snapshot) and the same enriched communities.
        // snapshotTs legitimately differs (caller-supplied `now` varies between
        // polls), so byte-for-byte equality is not the right assertion here.
        #expect(first.generatedTs == "T1")
        #expect(second.generatedTs == "T1")
        #expect(first.communities == second.communities)
    }

    @Test("A new snapshot invalidates the cache — fresh decode and enrichment")
    func newSnapshotInvalidatesCache() async throws {
        let manager = try await makeStartedManager()
        defer { Task { await manager.stop() } }
        let store = try await manager.statsStore()

        try await store.writeTopologySnapshot(
            estate: "estate-cache", generatedAt: Date(timeIntervalSince1970: 1_000),
            payload: snapshotJSON(generatedTs: "T1", code: "510"))
        _ = try await manager.graphPayload(now: Date(timeIntervalSince1970: 2_000))

        // Governor writes a NEW snapshot (different bytes): the next poll
        // must serve the new content, not the cached old enrichment.
        try await store.writeTopologySnapshot(
            estate: "estate-cache", generatedAt: Date(timeIntervalSince1970: 1_300),
            payload: snapshotJSON(generatedTs: "T2", code: "700"))
        let after = try await manager.graphPayload(now: Date(timeIntervalSince1970: 2_300))

        #expect(after.generatedTs == "T2")
    }
}
