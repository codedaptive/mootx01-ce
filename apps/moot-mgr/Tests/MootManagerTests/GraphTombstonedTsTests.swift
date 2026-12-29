// GraphTombstonedTsTests.swift
//
// Wire-contract tests for the graph and event payloads (moot-mgr store-read leg).
//
//   Dissolution — GraphNodePayload/GraphEdgePayload carry an optional
//        `tombstonedTs` (ISO-8601, null = alive now) with the same explicit-
//        null encode and absent-key-tolerant decode, so tombstoned drawers
//        and tunnels are preserved in the stored snapshot for playback rendering.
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

// MARK: - Dissolution: tombstonedTs on graph nodes/edges

struct GraphTombstonedTsTests {

    @Test("Stored graph snapshot decodes tombstonedTs on nodes and edges")
    func proxyDecodesTombstonedTs() throws {
        // A dead node ships the sentinel communityId -1 / centrality 0.0 and a
        // dead tunnel edge carries its real endpoints; live entries pin null.
        let wire = """
        {"nodes":[{"id":"n1","nounType":1,"communityId":0,"centrality":0.5,
                   "anomaly":false,"lastActiveTs":null,
                   "createdTs":"2026-06-01T08:00:00Z","tombstonedTs":null},
                  {"id":"n2","nounType":1,"communityId":-1,"centrality":0.0,
                   "anomaly":false,"lastActiveTs":null,
                   "createdTs":"2026-06-01T08:00:00Z",
                   "tombstonedTs":"2026-06-09T20:13:05Z"}],
         "edges":[{"source":"n1","target":"n2","edgeType":"tunnel",
                   "weight":0.9,"decayedWeight":0.7,
                   "createdTs":"2026-06-01T08:00:00Z",
                   "tombstonedTs":"2026-06-09T20:13:05Z"},
                  {"source":"n1","target":"n1","edgeType":"kgFact",
                   "weight":0.4,"decayedWeight":0.3,"createdTs":null,
                   "tombstonedTs":null}],
         "structurePending":false,
         "communities":[]}
        """
        let proxy = try JSONDecoder().decode(StoredGraphPayload.self,
                                             from: Data(wire.utf8))
        #expect(proxy.nodes.first?.tombstonedTs == nil)
        #expect(proxy.nodes.last?.tombstonedTs == "2026-06-09T20:13:05Z")
        #expect(proxy.nodes.last?.communityId == -1)
        #expect(proxy.nodes.last?.centrality == 0.0)
        #expect(proxy.edges.first?.tombstonedTs == "2026-06-09T20:13:05Z")
        #expect(proxy.edges.first?.createdEpochSeconds == 1_780_300_800)
        #expect(proxy.edges.first?.tombstonedEpochSeconds == 1_781_035_985)
        // kgFact derived edges remain live-facts-only: tombstonedTs null.
        #expect(proxy.edges.last?.tombstonedTs == nil)
    }

    @Test("Compact edges append factual epoch seconds and leave derived edges four fields")
    func compactEdgeTemporalShape() throws {
        let nodes = [
            GraphNodePayload(id: "a", communityId: 0, centrality: 1, anomaly: false,
                             createdTs: nil, tombstonedTs: nil),
            GraphNodePayload(id: "b", communityId: 0, centrality: 0.5, anomaly: false,
                             createdTs: nil, tombstonedTs: nil),
        ]
        let edges = [
            GraphEdgePayload(source: "a", target: "b", edgeType: "tunnel", weight: 1,
                             createdTs: "2026-06-01T08:00:00Z",
                             tombstonedTs: "2026-06-09T20:13:05Z"),
            GraphEdgePayload(source: "a", target: "b", edgeType: "kgFact", weight: 0.3,
                             createdTs: nil, tombstonedTs: nil),
        ]
        let payload = GraphPayload(nodes: nodes, edges: edges, communities: [], analytics: [],
                                   structurePending: false, pending: [], generatedTs: nil,
                                   estate: "test", snapshotTs: "2026-06-10T00:00:00Z")
        let obj = try #require(JSONSerialization.jsonObject(with: APIJSON.encode(payload)) as? [String: Any])
        let compact = try #require(obj["edges"] as? [[Any]])
        #expect((obj["edgeTimeOrigin"] as? NSNumber)?.int64Value == 1_780_300_800)
        #expect(compact[0].count == 6)
        #expect((compact[0][4] as? NSNumber)?.int64Value == 0)
        #expect((compact[0][5] as? NSNumber)?.int64Value == 735_185)
        #expect(compact[1].count == 4)
    }

    @Test("StoredGraphPayload decode tolerates a snapshot that omits tombstonedTs entirely")
    func proxyToleratesMissingTombstonedTs() throws {
        let wire = """
        {"nodes":[{"id":"n1","nounType":1,"communityId":0,"centrality":0.5,
                   "anomaly":false,"lastActiveTs":null}],
         "edges":[{"source":"n1","target":"n1","edgeType":"tunnel",
                   "weight":0.9,"decayedWeight":0.7}],
         "structurePending":false}
        """
        let proxy = try JSONDecoder().decode(StoredGraphPayload.self,
                                             from: Data(wire.utf8))
        #expect(proxy.nodes.first?.tombstonedTs == nil)
        #expect(proxy.edges.first?.tombstonedTs == nil)
    }

    @Test("Node and edge payloads re-encode tombstonedTs with an explicit null")
    func tombstonedTsExplicitNull() throws {
        let node = GraphNodePayload(id: "n1", communityId: 0,
                                    centrality: 0.5, anomaly: false,
                                    createdTs: nil, tombstonedTs: nil)
        let nodeObj = try jsonDict(node)
        #expect(nodeObj.keys.contains("tombstonedTs"), "tombstonedTs key must be present")
        #expect(nodeObj["tombstonedTs"] is NSNull, "nil tombstonedTs must encode as JSON null")

        let edge = GraphEdgePayload(source: "a", target: "b", edgeType: "kgFact",
                                    weight: 0.4, tombstonedTs: nil)
        let edgeObj = try jsonDict(edge)
        #expect(edgeObj.keys.contains("tombstonedTs"))
        #expect(edgeObj["tombstonedTs"] is NSNull)
    }

    @Test("A dead-node fixture round-trips tombstonedTs decode → encode — extra keys tolerated")
    func deadNodeRoundTrip() throws {
        // The stored snapshot may carry nounType and lastActiveTs, which are not
        // part of the wire format.  They are silently ignored on decode.
        let wire = """
        {"id":"dead-1","nounType":0,"communityId":-1,"centrality":0.0,
         "anomaly":false,"lastActiveTs":null,
         "createdTs":"2026-06-01T08:00:00Z",
         "tombstonedTs":"2026-06-09T20:13:05Z"}
        """
        let node = try JSONDecoder().decode(GraphNodePayload.self,
                                            from: Data(wire.utf8))
        #expect(node.tombstonedTs == "2026-06-09T20:13:05Z")

        let obj = try jsonDict(node)
        #expect((obj["tombstonedTs"] as? String) == "2026-06-09T20:13:05Z")
        #expect((obj["createdTs"] as? String) == "2026-06-01T08:00:00Z")
        #expect((obj["communityId"] as? Int) == -1)
        #expect((obj["centrality"] as? Double) == 0.0)
    }
}
