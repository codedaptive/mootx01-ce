// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// GraphAPITests.swift
//
// The resident host serves the Topology read endpoint's full graph payload
// (GET /api/graph without a v4 level; the levels are in TopologyLevelRouteTests.swift).
//
// /api/graph projects the VizGraph analytic overlay the resident host CAN read
// from the ObserverSink stats store (per-estate community count, centrality /
// anomaly / NMF / decay completion signals), and marks per-node/per-edge
// STRUCTURE as pending — moot-mgr is a pure observer with no estate access, so
// it serves what is available and never fabricates nodes/edges. All of
// /api/graph rides the same 127.0.0.1-only, read-only listener.
//
// These tests start a real host.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - /api/graph shape

struct GraphAPITests {

    @Test("GET /api/graph returns the topology snapshot envelope shape")
    func graphEnvelopeShape() async throws {
        let (host, port) = try await graphAPIMakeStartedHost { try await graphAPISeedVizGraph($0, estate: "home") }
        defer { Task { await host.stop() } }

        let (status, ctype, _) = try await graphAPIHttpGET(port: port, path: "/api/graph")
        #expect(status == 200)
        #expect(ctype?.hasPrefix("application/json") == true)

        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        // Compact format: nodes are parallel arrays (ids, communityId, ...), not a
        // per-object "nodes" array. Edges are compact [[si,ti,w,et]]. codes/codeIndex
        // are the dictionary-encoded per-node classification codes, always present
        // alongside the other parallel arrays.
        for key in ["ids", "communityId", "centrality", "anomaly", "createdTs",
                    "tombstoned", "codes", "codeIndex", "edges", "edgeTimeOrigin", "communities", "analytics",
                    "positionQ16", "representatives", "folds", "bridges", "topologyVersion",
                    "coordinateFrameVersion", "viewLevel", "focusKey", "activityIds", "activityKeys",
                    "totalNodeCount", "totalEdgeCount", "lodTruncated",
                    "structurePending", "pending", "generatedTs", "estate", "snapshotTs"] {
            #expect(obj[key] != nil, "missing /api/graph field: \(key)")
        }
    }

    @Test("Structure is pending and nodes/edges are empty, never fabricated")
    func structurePending() async throws {
        let (host, port) = try await graphAPIMakeStartedHost { try await graphAPISeedVizGraph($0, estate: "home") }
        defer { Task { await host.stop() } }
        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        #expect((obj["structurePending"] as? Bool) == true)
        // Compact format: nodes are parallel arrays. When structurePending is true,
        // all parallel arrays are empty (no nodes, no edges).
        #expect((obj["ids"] as? [Any])?.isEmpty == true, "ids must be empty when pending")
        #expect((obj["edges"] as? [Any])?.isEmpty == true, "edges must be empty when pending")
        // codes/codeIndex are always present, empty on the fallback path.
        #expect((obj["codes"] as? [Any])?.isEmpty == true, "codes must be empty when pending")
        #expect((obj["codeIndex"] as? [Any])?.isEmpty == true, "codeIndex must be empty when pending")
        // The gap is enumerated honestly, not silently empty.
        #expect((obj["pending"] as? [Any])?.isEmpty == false)
        // generatedTs is null when no snapshot has been written.
        #expect(obj.keys.contains("generatedTs"), "generatedTs key must be present on wire")
        #expect(obj["generatedTs"] is NSNull, "generatedTs is null when no snapshot")
    }

    @Test("Analytic overlay surfaces the five VizGraph signals from the store")
    func analyticsOverlay() async throws {
        let (host, port) = try await graphAPIMakeStartedHost { try await graphAPISeedVizGraph($0, estate: "home") }
        defer { Task { await host.stop() } }
        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        let analytics = obj["analytics"] as? [[String: Any]] ?? []
        let signals = Set(analytics.compactMap { $0["signal"] as? String })
        #expect(signals == ["community.assignment", "centrality.score",
                            "nmf.factor", "anomaly.flag", "edge.decayed_weight"])
        // Each row carries estate, value, ts, sampleCount.
        let row = try #require(analytics.first)
        for key in ["estate", "signal", "value", "ts", "sampleCount"] {
            #expect(row.keys.contains(key), "missing analytic row field: \(key)")
        }
    }

    @Test("community.assignment value drives the fallback community count")
    func communityRollup() async throws {
        let (host, port) = try await graphAPIMakeStartedHost { try await graphAPISeedVizGraph($0, estate: "home") }
        defer { Task { await host.stop() } }
        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        let communities = obj["communities"] as? [[String: Any]] ?? []
        // Seeded community.assignment value = 3 → three legend entries for "home".
        #expect(communities.count == 3)
        // Wire shape is {id, code, label, size} (community enrichment). The local fallback
        // knows only the count: code and label are explicit nulls (no udcCode
        // locally) and size is 0 (member counts unknown without ARIA structure).
        let row = try #require(communities.first)
        #expect(Set(row.keys) == ["id", "code", "label", "size"])
        #expect(row["code"] is NSNull)
        #expect(row["label"] is NSNull)
        #expect((row["size"] as? Int) == 0)
        // Ids are a stable running index across the fallback rollup.
        let ids = communities.compactMap { $0["id"] as? Int }
        #expect(ids == [0, 1, 2])
    }

    @Test("?estate= filters the analytic overlay to one estate")
    func estateFilter() async throws {
        let (host, port) = try await graphAPIMakeStartedHost { store in
            try await graphAPISeedVizGraph(store, estate: "home")
            try await graphAPISeedVizGraph(store, estate: "work")
        }
        defer { Task { await host.stop() } }

        let all = try await graphAPIJsonObject(port: port, path: "/api/graph")
        let allEstates = Set(((all["analytics"] as? [[String: Any]]) ?? [])
            .compactMap { $0["estate"] as? String })
        #expect(allEstates == ["home", "work"])
        #expect((all["estate"] as? String) == "all")

        let filtered = try await graphAPIJsonObject(port: port, path: "/api/graph?estate=work")
        let oneEstate = Set(((filtered["analytics"] as? [[String: Any]]) ?? [])
            .compactMap { $0["estate"] as? String })
        #expect(oneEstate == ["work"])
        #expect((filtered["estate"] as? String) == "work")
    }

    @Test("Non-VizGraph metrics are excluded from the graph overlay")
    func excludesNonVizMetrics() async throws {
        let (host, port) = try await graphAPIMakeStartedHost { store in
            try await graphAPISeedVizGraph(store, estate: "home")
            try await store.insertMetric(name: "locus.op", value: 1,
                                         tags: ["estate": "home"], ts: 200, dropboxID: "locuskit")
        }
        defer { Task { await host.stop() } }
        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        let signals = Set(((obj["analytics"] as? [[String: Any]]) ?? [])
            .compactMap { $0["signal"] as? String })
        #expect(!signals.contains("locus.op"))
    }

    @Test("Empty store yields an honest empty overlay, still pending")
    func emptyStore() async throws {
        let (host, port) = try await graphAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        #expect((obj["analytics"] as? [Any])?.isEmpty == true)
        #expect((obj["communities"] as? [Any])?.isEmpty == true)
        #expect((obj["structurePending"] as? Bool) == true)
    }

    @Test("community.assignment value is capped at 10,000 — guards unbounded allocation")
    func communityCountCap() async throws {
        // A crafted metric with a value far above any sane community count.
        // The cap (10_000) prevents an unbounded allocation loop in graphPayload().
        // An event with the same dropboxID is required so graphPayload()'s
        // event-derived dropboxID lookup finds the metric.
        let (host, port) = try await graphAPIMakeStartedHost { store in
            try await store.insertEvent(kind: "capture", nounType: 0, rowID: "",
                                        estate: "home", ts: 90, dropboxID: "substrateml")
            try await store.insertMetric(
                name: "community.assignment", value: 999_999,
                tags: ["estate": "home", "node_count": "12", "community_count": "999999"],
                ts: 100, dropboxID: "substrateml")
        }
        defer { Task { await host.stop() } }
        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph")
        let communities = obj["communities"] as? [[String: Any]] ?? []
        // The cap is 10,000 — never more than that regardless of the stored value.
        #expect(communities.count <= 10_000)
        #expect(communities.count == 10_000)
    }

    // End-to-end /api/graph chain: governor writes a topology snapshot →
    // moot-mgr reads it → HTTP response carries real structure
    // (structurePending: false, nodes non-empty).
    @Test("Graph endpoint returns real structure when a topology snapshot is present")
    func graphEndpointReturnsRealStructureWhenSnapshotPopulated() async throws {
        // Minimal valid StoredGraphPayload that the autonomic governor writes.
        // The store accepts any UTF-8 bytes; we produce JSON that the governor
        // would produce: structurePending:false, at least one node.
        let snapshotJSON = Data("""
        {"nodes":[{"id":"node-fixture-1","nounType":0,"communityId":0,
          "centrality":0.5,"anomaly":false,"lastActiveTs":null,
          "createdTs":"2020-01-01T00:00:00Z","tombstonedTs":null}],
         "edges":[],
         "structurePending":false,
         "generatedTs":"2020-01-01T00:00:00Z"}
        """.utf8)
        let (host, port) = try await graphAPIMakeStartedHost { store in
            // Write a topology snapshot for estate "fixture-estate" so the
            // chain store.write → store.read → graphPayload → HTTP is exercised.
            try await store.writeTopologySnapshot(
                estate: "fixture-estate",
                generatedAt: Date(timeIntervalSince1970: 1_577_836_800), // 2020-01-01
                payload: snapshotJSON
            )
        }
        defer { Task { await host.stop() } }

        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph?estate=fixture-estate")

        // structurePending must be false when a snapshot is present.
        #expect((obj["structurePending"] as? Bool) == false)
        // Compact format: nodes are encoded as parallel arrays.
        // The `ids` array carries node UUIDs; `"nodes"` key is absent.
        let ids = obj["ids"] as? [String] ?? []
        #expect(ids.count == 1, "compact ids array must have 1 entry")
        #expect(ids.first == "node-fixture-1", "first id must be node-fixture-1")
        #expect((obj["positionQ16"] as? String)?.isEmpty == true,
                "legacy snapshots without coordinates must retain layout fallback")
    }

    // udcCode end-to-end: governor writes a snapshot whose nodes carry udcCode →
    // moot-mgr decodes and dictionary-encodes → HTTP response carries codes/codeIndex.
    @Test("Graph endpoint dictionary-encodes per-node udcCode as codes/codeIndex")
    func graphEndpointDictionaryEncodesNodeCodes() async throws {
        let snapshotJSON = Data("""
        {"nodes":[{"id":"node-a","communityId":0,"centrality":0.5,"anomaly":false,
                   "createdTs":null,"tombstonedTs":null,"udcCode":"657"},
                  {"id":"node-b","communityId":0,"centrality":0.6,"anomaly":false,
                   "createdTs":null,"tombstonedTs":null,"udcCode":"615.85"},
                  {"id":"node-c","communityId":0,"centrality":0.7,"anomaly":false,
                   "createdTs":null,"tombstonedTs":null,"udcCode":"657"},
                  {"id":"node-d","communityId":0,"centrality":0.8,"anomaly":false,
                   "createdTs":null,"tombstonedTs":null}],
         "edges":[],
         "structurePending":false,
         "generatedTs":"2020-01-01T00:00:00Z"}
        """.utf8)
        let (host, port) = try await graphAPIMakeStartedHost { store in
            try await store.writeTopologySnapshot(
                estate: "codes-estate",
                generatedAt: Date(timeIntervalSince1970: 1_577_836_800),
                payload: snapshotJSON
            )
        }
        defer { Task { await host.stop() } }

        let obj = try await graphAPIJsonObject(port: port, path: "/api/graph?estate=codes-estate")
        let ids = obj["ids"] as? [String] ?? []
        #expect(ids == ["node-a", "node-b", "node-c", "node-d"])
        let codes = obj["codes"] as? [String] ?? []
        let codeIndex = obj["codeIndex"] as? [Int] ?? []
        // Deduped, first-seen order: "657" (node-a) before "615.85" (node-b).
        #expect(codes == ["657", "615.85"])
        // node-a→0, node-b→1, node-c→0 (reused slot), node-d→-1 (no code).
        #expect(codeIndex == [0, 1, 0, -1])
    }
}
