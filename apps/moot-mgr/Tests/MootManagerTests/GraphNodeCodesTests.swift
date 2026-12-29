// GraphNodeCodesTests.swift
//
// Wire-contract tests for the graph and event payloads (moot-mgr store-read leg).
//
// These tests build payloads in memory. The ones that read a started manager's
// store (event projection, eventsPayload, the topology enrichment cache) are in
// the integration target's VizV2ProxyTests.swift.

import Testing
import Foundation
import ObserverSink
import LatticeLib
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Per-node classification codes, dictionary-encoded on GraphPayload

struct GraphNodeCodesTests {

    @Test("codes dedupe in first-seen order; codeIndex is parallel to ids with -1 for no code")
    func codesDedupeFirstSeenOrder() throws {
        // n1="657", n2="615.85", n3="657" (repeat — must reuse n1's slot, not
        // append a duplicate), n4 has no udcCode at all (absent → sentinel -1).
        let nodes = [
            GraphNodePayload(id: "n1", communityId: 0, centrality: 0.1, anomaly: false,
                             createdTs: nil, tombstonedTs: nil, udcCode: "657"),
            GraphNodePayload(id: "n2", communityId: 0, centrality: 0.2, anomaly: false,
                             createdTs: nil, tombstonedTs: nil, udcCode: "615.85"),
            GraphNodePayload(id: "n3", communityId: 0, centrality: 0.3, anomaly: false,
                             createdTs: nil, tombstonedTs: nil, udcCode: "657"),
            GraphNodePayload(id: "n4", communityId: 0, centrality: 0.4, anomaly: false,
                             createdTs: nil, tombstonedTs: nil, udcCode: nil),
        ]
        let payload = GraphPayload(
            nodes: nodes, edges: [], communities: [], analytics: [],
            structurePending: false, pending: [], generatedTs: nil,
            estate: "test", snapshotTs: "2026-07-09T00:00:00.000Z"
        )
        let obj = try jsonDict(payload)
        #expect((obj["codes"] as? [String]) == ["657", "615.85"])
        #expect((obj["codeIndex"] as? [Int]) == [0, 1, 0, -1])
    }

    @Test("Empty-string udcCode is the same sentinel as absent — never a dictionary entry")
    func emptyCodeIsSentinelNotDictionaryEntry() throws {
        let nodes = [
            GraphNodePayload(id: "n1", communityId: 0, centrality: 0.1, anomaly: false,
                             createdTs: nil, tombstonedTs: nil, udcCode: ""),
            GraphNodePayload(id: "n2", communityId: 0, centrality: 0.2, anomaly: false,
                             createdTs: nil, tombstonedTs: nil, udcCode: "540"),
        ]
        let payload = GraphPayload(
            nodes: nodes, edges: [], communities: [], analytics: [],
            structurePending: false, pending: [], generatedTs: nil,
            estate: "test", snapshotTs: "2026-07-09T00:00:00.000Z"
        )
        let obj = try jsonDict(payload)
        #expect((obj["codes"] as? [String]) == ["540"])
        #expect((obj["codeIndex"] as? [Int]) == [-1, 0])
    }

    @Test("StoredGraphPayload tolerates a snapshot predating udcCode — every node gets -1")
    func decodeToleratesSnapshotPredatingUdcCode() throws {
        let wire = """
        {"nodes":[{"id":"n1","communityId":0,"centrality":0.5,"anomaly":false},
                  {"id":"n2","communityId":1,"centrality":0.6,"anomaly":false}],
         "edges":[],
         "structurePending":false}
        """
        let proxy = try JSONDecoder().decode(StoredGraphPayload.self, from: Data(wire.utf8))
        #expect(proxy.nodes.map(\.udcCode) == [nil, nil])

        let payload = GraphPayload(
            nodes: proxy.nodes, edges: proxy.edges, communities: [], analytics: [],
            structurePending: false, pending: [], generatedTs: nil,
            estate: "test", snapshotTs: "2026-07-09T00:00:00.000Z"
        )
        let obj = try jsonDict(payload)
        #expect((obj["codes"] as? [String]) == [])
        #expect((obj["codeIndex"] as? [Int]) == [-1, -1])
    }

    @Test("Node payload re-encodes udcCode with an explicit null when absent")
    func udcCodeExplicitNullWhenAbsent() throws {
        let node = GraphNodePayload(id: "n1", communityId: 0, centrality: 0.5, anomaly: false,
                                    createdTs: nil, tombstonedTs: nil, udcCode: nil)
        let obj = try jsonDict(node)
        #expect(obj.keys.contains("udcCode"), "udcCode key must be present")
        #expect(obj["udcCode"] is NSNull, "nil udcCode must encode as JSON null")

        let coded = GraphNodePayload(id: "n2", communityId: 0, centrality: 0.5, anomaly: false,
                                     createdTs: nil, tombstonedTs: nil, udcCode: "657")
        let codedObj = try jsonDict(coded)
        #expect((codedObj["udcCode"] as? String) == "657")
    }

    @Test("Local-fallback GraphPayload (no nodes) emits codes/codeIndex as empty, never null")
    func fallbackEmitsEmptyArraysNotNull() throws {
        let payload = GraphPayload(
            nodes: [], edges: [], communities: [], analytics: [],
            structurePending: true,
            pending: ["topology snapshot not yet available"],
            generatedTs: nil, estate: "all", snapshotTs: "2026-07-09T00:00:00.000Z"
        )
        let obj = try jsonDict(payload)
        #expect((obj["codes"] as? [Any])?.isEmpty == true)
        #expect((obj["codeIndex"] as? [Any])?.isEmpty == true)
        #expect(!(obj["codes"] is NSNull))
        #expect(!(obj["codeIndex"] is NSNull))
    }
}
