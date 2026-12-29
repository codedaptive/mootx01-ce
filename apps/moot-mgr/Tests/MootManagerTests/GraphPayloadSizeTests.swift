// GraphPayloadSizeTests.swift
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

// MARK: - Payload size: dropped fields must not appear in encoded output

struct GraphPayloadSizeTests {

    /// Build a `GraphPayload` containing 50 k nodes and 100 edges and verify:
    ///
    /// 1. **Compact wire format**: `ids`, `communityId`, `centrality`,
    ///    `anomaly`, `createdTs`, `tombstoned` parallel arrays are present;
    ///    the per-object `nodes` key is absent; edges are compact `[[si,ti,w,et]]`.
    /// 2. **Absent fields**: `nounType`, `lastActiveTs` (stored-snapshot
    ///    fields), `decayedWeight` (edge field) must not appear on the wire.
    /// 3. **Size ceiling**: 50 k-node payload must encode to fewer than 5 MB.
    ///    The per-object format would be ~5.6 MB for the same fixture; the
    ///    compact format is ~1 MB (short IDs used in test).
    /// 4. **Code dictionary**: ~135 distinct classification codes
    ///    cycled across the 50k nodes dictionary-encode as `codes`/`codeIndex`
    ///    without meaningfully moving the payload size — the dictionary is
    ///    sized to the distinct-code count, not the node count.
    @Test("50k-node GraphPayload encodes in compact parallel format and within 5 MB ceiling")
    func fiftyKNodePayloadSizeAndFieldAbsence() throws {
        // Build 50,000 minimal nodes and a small edge set to exercise both types.
        // IDs are short strings to keep the fixture realistic but not bloated by UUIDs.
        // ~135 distinct classification codes cycled across the nodes —
        // exercises the dictionary encoder at a realistic distinct-code count.
        let distinctCodeCount = 135
        let nodes = (0..<50_000).map { i in
            GraphNodePayload(id: "\(i)", communityId: i % 16,
                             centrality: 0.5, anomaly: false,
                             createdTs: nil, tombstonedTs: nil,
                             udcCode: String(format: "%03d", i % distinctCodeCount))
        }
        let edges = (0..<100).map { i in
            GraphEdgePayload(source: "\(i)", target: "\(i + 1)",
                             edgeType: "tunnel", weight: 0.8,
                             tombstonedTs: nil)
        }
        let payload = GraphPayload(
            nodes: nodes,
            edges: edges,
            communities: [],
            analytics: [],
            structurePending: false,
            pending: [],
            generatedTs: "2026-07-05T00:00:00.000Z",
            estate: "test",
            snapshotTs: "2026-07-05T00:00:00.000Z"
        )

        let data = try APIJSON.encode(payload)
        let text = String(data: data, encoding: .utf8) ?? ""

        // --- Size gate: compact format + 135-code dictionary must be under 5 MB ---
        // Compact parallel arrays + [[si,ti,w,et]] edges: ~1 MB for this short-ID fixture.
        // The per-object format would be ~5.6 MB — compact saves 4.6 MB. The
        // 135-entry code dictionary adds well under 1 KB (dictionary sized to distinct
        // codes, not the 50k node count) plus one Int per node for codeIndex.
        #expect(data.count < 5_000_000,
                "50k-node compact payload with 135-code dictionary must be < 5 MB; got \(data.count) bytes")

        // --- Compact format presence gate ---
        // Top-level parallel-array keys must be present.
        #expect(text.contains("\"ids\""),
                "compact format must emit \"ids\" parallel array key")
        #expect(text.contains("\"communityId\""),
                "compact format must emit \"communityId\" parallel array key")
        #expect(text.contains("\"centrality\""),
                "compact format must emit \"centrality\" parallel array key")
        #expect(text.contains("\"codes\""),
                "compact format must emit \"codes\" dictionary key (V2-P1b)")
        #expect(text.contains("\"codeIndex\""),
                "compact format must emit \"codeIndex\" parallel array key (V2-P1b)")
        // Per-object \"nodes\" key must NOT appear (the wire uses parallel arrays).
        #expect(!text.contains("\"nodes\""),
                "compact format must not emit old per-object \"nodes\" key")
        // Edges in compact [[si,ti,w,et]] format have no \"source\" or \"target\" keys.
        #expect(!text.contains("\"source\""),
                "compact edges must not contain per-edge \"source\" key")
        #expect(!text.contains("\"target\""),
                "compact edges must not contain per-edge \"target\" key")

        // --- Field-absence gate: dropped fields must not appear in wire output ---
        #expect(!text.contains("\"nounType\""),
                "nounType must not appear in wire output")
        #expect(!text.contains("\"lastActiveTs\""),
                "lastActiveTs must not appear in wire output")
        #expect(!text.contains("\"decayedWeight\""),
                "decayedWeight must not appear in wire output")

        // createdTs appears once (as the parallel array key) not 50k times.
        let createdTsKeyCount = text.components(separatedBy: "\"createdTs\"").count - 1
        #expect(createdTsKeyCount == 1, "createdTs must appear once (parallel array key), got \(createdTsKeyCount)")

        // --- Code dictionary gate: sized to distinct codes, never per-node ---
        // "udcCode" is a stored-node field, not a GraphPayload wire key — it must not
        // leak onto the compact wire (codes/codeIndex are the only wire representation).
        #expect(!text.contains("\"udcCode\""),
                "udcCode must not appear on the GraphPayload wire (dictionary-encoded instead)")
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let codes = obj?["codes"] as? [String] ?? []
        let codeIndex = obj?["codeIndex"] as? [Int] ?? []
        #expect(codes.count == distinctCodeCount,
                "codes dictionary must hold exactly \(distinctCodeCount) distinct entries, got \(codes.count)")
        #expect(codeIndex.count == 50_000,
                "codeIndex must be parallel to ids (50k entries), got \(codeIndex.count)")
        #expect(codeIndex.allSatisfy { $0 >= 0 && $0 < distinctCodeCount },
                "every codeIndex entry must be a valid index into codes (no -1s expected — every node has a code)")
    }
}
