// LatticeDistanceTests.swift
//
// Lattice distance per cookbook § 8.3. Test suite for
// Sources/SubstrateML/LatticeDistance.swift, including the synthetic
// MockGraph adjacency provider.

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateML

/// Synthetic adjacency provider for tests. Edges are inserted symmetrically.
private final class MockGraph: WikidataAdjacencyProvider {
    private var adj: [UInt64: Set<UInt64>] = [:]

    @discardableResult
    func edge(_ a: UInt64, _ b: UInt64) -> MockGraph {
        adj[a, default: []].insert(b)
        adj[b, default: []].insert(a)
        return self
    }

    func neighbors(of qid: UInt64) -> Set<UInt64> {
        adj[qid] ?? []
    }
}

@Suite("LatticeDistance")
struct LatticeDistanceTests {

    private let tol = 1e-9

    @Test func hashedDistance() {
        let a = LatticeAnchor.udcQid("004", qid: "Q1")
        let same = LatticeAnchor.udcQid("004", qid: "Q1")
        let otherUDC = LatticeAnchor.udcQid("004.42", qid: "Q1")
        let otherQID = LatticeAnchor.udcQid("004", qid: "Q2")
        #expect(LatticeDistance.distance(a, same) == 0)
        #expect(LatticeDistance.distance(a, otherUDC) == 1)
        #expect(LatticeDistance.distance(a, otherQID) == 1)
    }

    @Test func hashedIsInSubtree() {
        let parent = LatticeAnchor.udcQid("004", qid: "Q1")
        #expect(LatticeDistance.isInSubtree(LatticeAnchor.udcQid("004", qid: "Q1"), of: parent))
        #expect(!LatticeDistance.isInSubtree(LatticeAnchor.udcQid("004.42", qid: "Q1"), of: parent))
        #expect(!LatticeDistance.isInSubtree(LatticeAnchor.udcQid("004", qid: "Q2"), of: parent))
    }

    // MARK: - UDC tree distance

    @Test("shared-prefix UDC codes: 004.42 vs 004.5 = 3/6")
    func udcSharedPrefix() {
        // lcp = "004.", len 4. len(a)=6, len(b)=5.
        // raw = (6-4)+(5-4) = 3. divisor = max(6,5) = 6. d = 3/6 = 0.5.
        let d = UDCTreeDistance.distance("004.42", "004.5")
        #expect(abs(d - 3.0 / 6.0) < tol)
    }

    // MARK: - Wikidata graph distance

    @Test("identical Q-IDs have zero graph distance")
    func wikidataIdenticalZero() {
        let g = MockGraph()
        #expect(WikidataGraphDistance.distance(from: 11_111, to: 11_111, provider: g) == 0.0)
    }

    @Test("null Q-ID yields maximal graph distance")
    func wikidataNullQidMaxDistance() {
        let g = MockGraph()
        #expect(WikidataGraphDistance.distance(from: 0, to: 11_111, provider: g) == 1.0)
        #expect(WikidataGraphDistance.distance(from: 11_111, to: 0, provider: g) == 1.0)
    }

    @Test("one-hop graph distance = 1 - exp(-1/3)")
    func wikidataDistance1Hop() {
        let g = MockGraph()
        g.edge(11_111, 22_222)
        let d = WikidataGraphDistance.distance(from: 11_111, to: 22_222, provider: g)
        let expected = 1.0 - exp(-1.0 / 3.0)
        #expect(abs(d - expected) < tol)
    }

    @Test("three-hop graph distance = 1 - exp(-1)")
    func wikidataDistance3Hop() {
        let g = MockGraph()
        g.edge(1, 2).edge(2, 3).edge(3, 4)
        let d = WikidataGraphDistance.distance(from: 1, to: 4, provider: g)
        let expected = 1.0 - exp(-1.0)
        #expect(abs(d - expected) < tol)
    }

    @Test("path beyond max depth returns maximal distance")
    func wikidataBeyondDepthReturnsMax() {
        let g = MockGraph()
        g.edge(1, 2).edge(2, 3).edge(3, 4).edge(4, 5).edge(5, 6)
        // Path 1→6 has length 5; maxDepth = 4 ⇒ unreachable ⇒ 1.0.
        #expect(WikidataGraphDistance.distance(from: 1, to: 6, provider: g) == 1.0)
    }

    // MARK: - Combined lattice distance

    @Test("combined lattice distance is reflexive")
    func latticeCombinedReflexive() {
        let g = MockGraph()
        let a = LatticeAnchorStr(udc: "004.42", qid: 11_111)
        let d = LatticeDistance.distance(a, a, provider: g, alphaUDC: 0.5, alphaQID: 0.5)
        #expect(abs(d) < tol)
    }

    @Test("combined lattice distance is the weighted sum of components")
    func latticeCombinedWeighted() {
        let g = MockGraph()
        g.edge(11_111, 22_222)
        let a = LatticeAnchorStr(udc: "004.42", qid: 11_111)
        let b = LatticeAnchorStr(udc: "004.5", qid: 22_222)
        let dUDC = UDCTreeDistance.distance("004.42", "004.5")
        let dQID = WikidataGraphDistance.distance(from: 11_111, to: 22_222, provider: g)
        let expected = 0.5 * dUDC + 0.5 * dQID
        let d = LatticeDistance.distance(a, b, provider: g, alphaUDC: 0.5, alphaQID: 0.5)
        #expect(abs(d - expected) < tol)
    }
}
