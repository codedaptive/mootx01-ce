// GraphCreatedTsTests.swift
//
// Wire-contract tests for the graph and event payloads (moot-mgr store-read leg).
//
//   GraphNodePayload carries an optional `createdTs` (ISO-8601 ingest
//        timestamp) decoded from the stored topology snapshot and re-encoded
//        as an explicit JSON null when absent.  nounType and lastActiveTs are
//        not emitted on the GraphNodePayload wire.
//        GraphEdgePayload carries createdTs and tombstonedTs (decayedWeight is
//        not part of it).  Stored snapshots with extra keys decode without error
//        (unknown keys are ignored).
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

// MARK: - createdTs on graph nodes and explicit edges

struct GraphCreatedTsTests {

    @Test("Stored graph snapshot decodes createdTs on nodes and explicit edges")
    func proxyDecodesCreatedTs() throws {
        // The stored snapshot may carry nounType, lastActiveTs and decayedWeight;
        // the wire does not carry them. Edge createdTs is retained so the compact
        // projection can restore replay.
        let wire = """
        {"nodes":[{"id":"n1","nounType":1,"communityId":0,"centrality":0.5,
                   "anomaly":false,"lastActiveTs":null,
                   "createdTs":"2026-06-09T20:13:05Z"}],
         "edges":[{"source":"n1","target":"n1","edgeType":"tunnel",
                   "weight":0.9,"decayedWeight":0.7,
                   "createdTs":"2026-06-09T20:13:05Z"},
                  {"source":"n1","target":"n1","edgeType":"kgFact",
                   "weight":0.4,"decayedWeight":0.3,"createdTs":null}],
         "structurePending":false,
         "communities":[]}
        """
        let proxy = try JSONDecoder().decode(StoredGraphPayload.self,
                                             from: Data(wire.utf8))
        // Node createdTs is still in the wire format — decoded correctly.
        #expect(proxy.nodes.first?.createdTs == "2026-06-09T20:13:05Z")
        // Explicit edge birth is retained; derived kgFact has no single birth.
        #expect(proxy.edges.count == 2)
        #expect(proxy.edges.first?.weight == 0.9)
        #expect(proxy.edges.first?.createdTs == "2026-06-09T20:13:05Z")
        #expect(proxy.edges.first?.createdEpochSeconds == 1_781_035_985)
        #expect(proxy.edges.last?.createdTs == nil)
    }

    @Test("StoredGraphPayload decode tolerates a snapshot that omits createdTs entirely")
    func proxyToleratesMissingCreatedTs() throws {
        let wire = """
        {"nodes":[{"id":"n1","nounType":1,"communityId":0,"centrality":0.5,
                   "anomaly":false,"lastActiveTs":null}],
         "edges":[{"source":"n1","target":"n1","edgeType":"tunnel",
                   "weight":0.9,"decayedWeight":0.7}],
         "structurePending":false}
        """
        let proxy = try JSONDecoder().decode(StoredGraphPayload.self,
                                             from: Data(wire.utf8))
        #expect(proxy.nodes.first?.createdTs == nil)
        // Edge has no createdTs field — verify it decoded correctly.
        #expect(proxy.edges.first?.tombstonedTs == nil)
        #expect(proxy.communities == nil)
    }

    @Test("Stored node and explicit-edge shapes preserve createdTs")
    func createdTsExplicitNull() throws {
        // Node: createdTs still on wire format — encodes as explicit null.
        let node = GraphNodePayload(id: "n1", communityId: 0,
                                    centrality: 0.5, anomaly: false,
                                    createdTs: nil, tombstonedTs: nil)
        let nodeObj = try jsonDict(node)
        #expect(nodeObj["createdTs"] is NSNull)
        // nounType and lastActiveTs must not appear in encoded output.
        #expect(!nodeObj.keys.contains("nounType"), "nounType must not be in wire output")
        #expect(!nodeObj.keys.contains("lastActiveTs"), "lastActiveTs must not be in wire output")

        // Derived edge: no factual birth, so the optional key stays absent.
        let edge = GraphEdgePayload(source: "a", target: "b", edgeType: "kgFact",
                                    weight: 0.4, tombstonedTs: nil)
        let edgeObj = try jsonDict(edge)
        #expect(!edgeObj.keys.contains("createdTs"), "createdTs must not be in edge wire output")
        #expect(!edgeObj.keys.contains("decayedWeight"), "decayedWeight must not be in edge wire output")

        let tunnel = GraphEdgePayload(source: "a", target: "b", edgeType: "tunnel",
                                      weight: 1.0, createdTs: "2026-06-09T20:13:05Z",
                                      tombstonedTs: nil)
        let tunnelObj = try jsonDict(tunnel)
        #expect((tunnelObj["createdTs"] as? String) == "2026-06-09T20:13:05Z")

        let stamped = GraphNodePayload(id: "n2", communityId: 1,
                                       centrality: 0.9, anomaly: true,
                                       createdTs: "2026-06-09T20:13:05Z",
                                       tombstonedTs: nil)
        let stampedObj = try jsonDict(stamped)
        #expect((stampedObj["createdTs"] as? String) == "2026-06-09T20:13:05Z")
    }
}
