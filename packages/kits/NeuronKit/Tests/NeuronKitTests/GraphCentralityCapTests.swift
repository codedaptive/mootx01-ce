// GraphCentralityCapTests.swift
//
// Cap tests for the NeuronKit graph-centrality path.
//
// Findings covered:
//   • KGFact clique cap: GraphCentralityAdjacency.build caps each KGFact
//     subject group at kgFactGroupCap (50) drawers, preventing O(n²) edge
//     explosion on pathological inputs. Also exercised for graphTopology via
//     NeuronKit.kgFactCliqueCap.
//   • Graph-centrality scan node cap: graphCentralityScanImpl applies the cap
//     through its nodeCap seam (production default 10 000, via graphCentralityScan). A scan over three
//     drawers with nodeCap 2 must score exactly the two smallest ids.
//
// Lock: the cap-gate scan test holds the shared Intellectus lock, because
// graphCentralityScanImpl reaches NeuronKit.keystones (EigenvalueCentrality,
// `centrality.score`) over live drawers and emits into the process-wide
// Intellectus sink. Constant and adjacency-build tests
// run lock-free because they do not emit. See
// IntellectusTestLock.swift.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
@testable import NeuronKit

// ──────────────────────────────────────────────────────────────────────────────
// MARK: - Fixtures
// ──────────────────────────────────────────────────────────────────────────────

private let epoch = Date(timeIntervalSince1970: 1_700_000_000)

/// Build a minimal live Drawer for cap tests — only the fields the cap paths read.
private func liveDrawer(id: String) -> Drawer {
    Drawer(
        id: id,
        content: "cap-test",
        parentNodeId: "root",
        addedBy: "test",
        filedAt: epoch,
        embeddingModelID: "none"
    )
}

/// Build a KGFact linking `drawerID` to `subject`.
private func fact(subject: String, drawerID: String) -> KGFact {
    KGFact(subject: subject, predicate: "is", object: "thing",
           sourceDrawerID: drawerID, filedAt: epoch)
}

// ──────────────────────────────────────────────────────────────────────────────
// MARK: - Cap constant assertions
// ──────────────────────────────────────────────────────────────────────────────

@Suite("NeuronKit cap constants")
struct CapConstantTests {

    @Test("kgFactCliqueCap is 50 (topology and centrality share the same ceiling)")
    func kgFactCliqueCap_is_50() {
        #expect(NeuronKit.kgFactCliqueCap == 50,
            "kgFactCliqueCap must be 50 — parity with KGFACT_CLIQUE_CAP in topology_analysis.rs")
    }

    @Test("GraphCentralityAdjacency.kgFactGroupCap is 50 (centrality and topology share the cap)")
    func kgFactGroupCap_is_50() {
        #expect(GraphCentralityAdjacency.kgFactGroupCap == 50,
            "kgFactGroupCap must equal kgFactCliqueCap (50) for cross-function consistency")
    }

}

// ──────────────────────────────────────────────────────────────────────────────
// MARK: - Cap gate through graphCentralityScan
// ──────────────────────────────────────────────────────────────────────────────

@Suite("graphCentralityScan node cap gate", .serialized)
struct GraphCentralityScanCapGateTests {

    /// Three drawers, fully connected by tunnels, scanned with a cap of two.
    /// Only the two smallest ids (ascending, the cap's ordering) may be scored.
    /// The third drawer must not appear in the persisted scores. Removing the
    /// cap gate from graphCentralityScanImpl puts all three into the scores and
    /// fails this test.
    @Test("scan with nodeCap 2 over 3 drawers scores only the two smallest ids")
    func scan_scoresOnlyCapSmallestIDs() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            // Deliberately unsorted, so the cap must select by ID rather than load order.
            let ids = ["d3", "d1", "d2"]
            for id in ids {
                await fake.addDrawer(id: id)
            }
            for (src, tgt) in [(0, 1), (1, 2), (0, 2)] {
                await fake.addTunnel(from: ids[src], to: ids[tgt])
            }

            try await AutonomicGovernor.graphCentralityScanImpl(
                substrate: fake.substrate, now: Date(timeIntervalSince1970: 1_700_000_000),
                nodeCap: 2)

            let json = await fake.meta(key: NeuronKitManifestKey.centralityScores)
            let data = try #require(json?.data(using: .utf8))
            let scores = try JSONDecoder().decode([String: Float].self, from: data)

            let expected = Set(ids.sorted().prefix(2))
            #expect(Set(scores.keys) == expected,
                "scored set must be exactly the two smallest ids under the cap; got \(Set(scores.keys).sorted())")
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// MARK: - KGFact clique cap — GraphCentralityAdjacency.build
// ──────────────────────────────────────────────────────────────────────────────

@Suite("GraphCentralityAdjacency KGFact group cap")
struct GraphCentralityKGFactCapTests {

    /// With 51 drawers all sharing one subject the uncapped pair count would be
    /// 51×50/2 = 1275. The cap truncates the group to 50, producing 50×49/2 = 1225.
    @Test("51 drawers on one KGFact subject produce at most 1 225 pairs (cap 50)")
    func build_caps_kgfact_group_at_50_drawers() {
        let cap = GraphCentralityAdjacency.kgFactGroupCap
        let overCount = cap + 1      // 51

        let drawers = (0..<overCount).map { liveDrawer(id: "d\($0)") }
        let facts = drawers.map { fact(subject: "generic-subject", drawerID: $0.id) }

        let graph = GraphCentralityAdjacency.build(drawers: drawers, tunnels: [], facts: facts)

        // Capped group: first `cap` (50) drawers sorted ascending produce
        // cap*(cap-1)/2 = 1225 edges.  An uncapped run would give 1275.
        let maxExpected = cap * (cap - 1) / 2   // 1225
        #expect(graph.edges.count <= maxExpected,
            "expected ≤\(maxExpected) edges from capped group, got \(graph.edges.count)")

        // All 51 drawers are present as nodes — the cap only removes bonds,
        // not nodes.
        #expect(graph.nodeIDs.count == overCount,
            "all \(overCount) drawers must appear in nodeIDs (cap removes edges, not nodes)")
    }

    /// With exactly 50 drawers the cap should NOT truncate — all 50×49/2 = 1225
    /// pairs must be produced.
    @Test("exactly 50 drawers on one KGFact subject produce the full 1 225 pairs (no truncation)")
    func build_does_not_cap_at_limit_boundary() {
        let cap = GraphCentralityAdjacency.kgFactGroupCap   // 50

        let drawers = (0..<cap).map { liveDrawer(id: "d\($0)") }
        let facts = drawers.map { fact(subject: "boundary-subject", drawerID: $0.id) }

        let graph = GraphCentralityAdjacency.build(drawers: drawers, tunnels: [], facts: facts)

        let expected = cap * (cap - 1) / 2   // 1225
        #expect(graph.edges.count == expected,
            "exactly \(cap) drawers must produce exactly \(expected) pairs (no cap truncation at limit)")
    }

    /// Tombstoned drawers must not appear in the node set or edge set.
    @Test("tombstoned drawers are excluded from the centrality graph")
    func build_excludes_tombstoned_drawers() {
        let live = liveDrawer(id: "live")
        let dead = Drawer(id: "dead", content: "x", parentNodeId: "root",
                          addedBy: "test", filedAt: epoch,
                          embeddingModelID: "none", tombstonedAt: epoch)

        let facts = [
            fact(subject: "s", drawerID: live.id),
            fact(subject: "s", drawerID: dead.id),
        ]
        let graph = GraphCentralityAdjacency.build(drawers: [live, dead], tunnels: [], facts: facts)

        // Only the live drawer is in the node set.
        #expect(graph.nodeIDs == ["live"])
        // No edges: the only other member of the group is dead, so no valid pair.
        #expect(graph.edges.isEmpty)
    }
}
