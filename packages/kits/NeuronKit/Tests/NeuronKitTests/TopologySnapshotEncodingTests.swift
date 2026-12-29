import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import NeuronKit

@Suite("TopologySnapshotEncoding")
struct TopologySnapshotEncodingTests {
    @Test("each containment input changes the token", arguments: [
        "parentNodeId", "trust", "state", "confidence", "treeName", "treeKind", "treeParent", "treeCount", "treeHidden", "revision"])
    func containmentTokenField(field: String) {
        func token(_ changed: Bool) -> String {
            let drawer = Drawer(id: "a", content: "a", parentNodeId: changed && field == "parentNodeId" ? "other-room" : "room",
                                addedBy: "test", filedAt: growthNow, embeddingModelID: "none",
                                provenance: changed && field == "confidence" ? 16 << 24 : 0,
                                adjectiveBitmap: changed && field == "trust" ? 1 << 18 : (changed && field == "state" ? 1 : 0),
                                lineageID: growthEstate, udcCode: "000")
            let node = EstateTreeNode(
                id: "room", parentId: changed && field == "treeParent" ? "other-wing" : "wing", depth: 2,
                kind: changed && field == "treeKind" ? .chest : .room,
                liveDrawerCount: changed && field == "treeCount" ? 2 : 1,
                isHidden: changed && field == "treeHidden", displayName: changed && field == "treeName" ? "Beta" : "Alpha",
                directDrawers: nil)
            return TopologyInputsToken(drawers: [drawer], tunnels: [], facts: [],
                                       tree: EstateNodeTree(rootId: "root", nodes: [node])).fingerprint
        }
        if field == "revision" {
            #expect(token(false).split(separator: ":")[1] == "lr1")
        } else {
            #expect(token(false) != token(true), "\(field)")
        }
    }

    @Test("drawer nodes spell trust, state and confidence and count the facts sourced from them")
    func drawerAdjectiveEncodings() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            // (state raw, state, trust raw, trust, confidence raw, confidence, facts naming the drawer)
            let rows: [(Int64, String, Int64, String, Int64, String, Int)] = [
                (0, "active", 0, "verbatim", 0, "null", 0),
                (1, "pending", 1, "observed", 16, "low", 1),
                (2, "contested", 2, "imported", 32, "medium", 2),
                (3, "accepted", 3, "canonical", 48, "high", 0),
                (16, "superseded", 4, "derived", 56, "verified", 3),
                (17, "decayed", 5, "proposed", 0, "null", 0),
                (18, "withdrawn", 6, "ambient", 0, "null", 0),
                (19, "expired", 0, "verbatim", 0, "null", 0),
                (32, "rejected", 0, "verbatim", 0, "null", 0),
                (33, "tombstoned", 0, "verbatim", 0, "null", 1)
            ]
            for (index, row) in rows.enumerated() {
                await fake.addDrawer(Drawer(
                    id: "Row-\(index)", content: "row \(index)", parentNodeId: "room", addedBy: "test",
                    filedAt: growthNow, embeddingModelID: "none", provenance: row.4 << 24,
                    adjectiveBitmap: row.0 | (row.2 << 18), lineageID: growthEstate, udcCode: "000"))
                for fact in 0..<row.6 {
                    // Lowercase source ids: the count matches ids case-insensitively.
                    await fake.addKGFact(KGFact(id: "fact-\(index)-\(fact)", subject: "s-\(index)-\(fact)",
                                                predicate: "is", object: "o", sourceDrawerID: "row-\(index)",
                                                filedAt: growthNow))
                }
            }
            let nodes = try #require(try await snapshot(fake)["nodes"] as? [[String: Any]])
            for (index, row) in rows.enumerated() {
                let node = try #require(nodes.first { $0["id"] as? String == "Row-\(index)" })
                #expect(node["state"] as? String == row.1, "row \(index)")
                #expect(node["trust"] as? String == row.3, "row \(index)")
                #expect(node["confidence"] as? String == row.5, "row \(index)")
                #expect(node["factCount"] as? Int == row.6, "row \(index)")
            }
        }
    }
}
