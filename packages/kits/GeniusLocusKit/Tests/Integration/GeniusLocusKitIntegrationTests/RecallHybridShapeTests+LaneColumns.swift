// RecallHybridShapeTests+LaneColumns.swift
// RecallHybridShapeTests: tests 1 to 4, the per-signal lane columns and the hybrid path's missing graph lane (suite declared in RecallHybridShapeTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallHybridShapeTests {
    // MARK: - 1. Hybrid .rrf

    /// Twin of Rust `hybrid_rrf_hits_carry_per_signal_columns`.
    @Test("hybrid .rrf hits carry each lane's own score and 0 where a lane did not supply the hit")
    func hybridRrfHitsCarryPerSignalColumns() async throws {
        let (kit, handle, ids, query, oracle) = try await openFourDrawerEstate()
        let result = try await kit.recall(handle, request(mode: .hybrid, scoring: .rrf, limit: 10, query: query), now: Self.t0.addingTimeInterval(3_600))
        // Under a question the locus lane supplies nothing:
        // the BM25 and vector lanes supply three drawers and the drawer no lane
        // matches is absent.
        #expect(Set(result.hits.map(\.id)) == Set([ids[0], ids[1], ids[2]]),
                "the BM25 and vector lanes supply three drawers; the unmatched drawer is absent (got \(result.hits.map(\.id)))")
        let byID = Dictionary(uniqueKeysWithValues: result.hits.map { ($0.id, $0) })
        let two = try #require(byID[ids[0]], "the two-lane drawer surfaces")
        let bm25Only = try #require(byID[ids[1]], "the BM25 drawer surfaces")
        let vectorOnly = try #require(byID[ids[2]], "the vector drawer surfaces")
        expectHybridColumns(two, oracle: oracle, label: "two lanes")
        expectHybridColumns(bm25Only, oracle: oracle, label: "BM25 only")
        expectHybridColumns(vectorOnly, oracle: oracle, label: "vector only")
        // The two-lane drawer holds the reciprocal-rank sum of its two first
        // ranks and leads.
        let wantFinal: Float = 1.0 / (60 + 1) + 1.0 / (60 + 1)
        #expect(abs(two.score.final - wantFinal) < 1e-6,
                "two lanes: final is the RRF sum \(wantFinal), got \(two.score.final)")
        #expect(result.hits.first?.id == ids[0], "the two-lane drawer leads under RRF")
        #expect(bm25Only.score.bm25 != bm25Only.score.final, "BM25-only: the column is not the fused final")
        #expect(vectorOnly.score.vector != vectorOnly.score.final, "vector-only: the column is not the fused final")
    }

    // MARK: - 2. Hybrid .raw

    /// Twin of Rust `hybrid_raw_hits_carry_per_signal_columns`.
    /// Under a question the merge is BM25 then vector (the locus list is
    /// empty): the two BM25 drawers in BM25 order, then the vector-only
    /// drawer, each with its entering lane's score as final.
    @Test("hybrid .raw hits carry each lane's own score and the entering lane's score as final")
    func hybridRawHitsCarryPerSignalColumns() async throws {
        let (kit, handle, ids, query, oracle) = try await openFourDrawerEstate()
        let result = try await kit.recall(handle, request(mode: .hybrid, scoring: .raw, limit: 10, query: query), now: Self.t0.addingTimeInterval(3_600))
        #expect(result.hits.map(\.id) == [ids[0], ids[1], ids[2]], "raw is the BM25 list then the vector list (got \(result.hits.map(\.id)))")
        for hit in result.hits {
            expectHybridColumns(hit, oracle: oracle, label: "raw \(hit.id)")
            let entering = oracle.bm25[hit.id] ?? oracle.vector[hit.id] ?? 0
            #expect(abs(hit.score.final - entering) < 1e-6,
                    "raw \(hit.id): final is the entering lane's score \(entering), got \(hit.score.final)")
        }
    }

    // MARK: - 3. CorpusOnly .rrf

    /// Twin of Rust `corpus_only_rrf_hits_carry_per_signal_columns`.
    @Test("corpusOnly .rrf hits carry the BM25 score and the Hamming similarity, locus 0")
    func corpusOnlyRrfHitsCarryPerSignalColumns() async throws {
        let (kit, handle, ids, query, oracle) = try await openFourDrawerEstate()

        let result = try await kit.recall(handle, request(mode: .corpusOnly, scoring: .rrf, limit: 10, query: query), now: Self.t0.addingTimeInterval(3_600))

        #expect(Set(result.hits.map(\.id)) == Set([ids[0], ids[1], ids[2]]),
                "the BM25 and vector lanes supply three drawers; the locus-only drawer is absent (got \(result.hits.map(\.id)))")
        let byID = Dictionary(uniqueKeysWithValues: result.hits.map { ($0.id, $0) })
        for id in [ids[0], ids[1], ids[2]] {
            let hit = try #require(byID[id], "\(id) surfaces")
            let wantBm25 = oracle.bm25[id] ?? 0
            let wantVector = oracle.vector[id] ?? 0
            #expect(hit.score.locus == 0, "\(id): corpusOnly has no locus lane (got \(hit.score.locus))")
            #expect(abs(hit.score.bm25 - wantBm25) < 1e-6,
                    "\(id): bm25 is the BM25 lane score \(wantBm25), got \(hit.score.bm25)")
            #expect(abs(hit.score.vector - wantVector) < 1e-6,
                    "\(id): vector is the Hamming similarity \(wantVector), got \(hit.score.vector)")
            #expect(hit.sources.contains(.corpusBM25) == (wantBm25 > 0), "\(id): BM25 provenance matches the column")
            #expect(hit.sources.contains(.vectorHamming) == (wantVector > 0), "\(id): vector provenance matches the column")
        }
        // The BM25-only and vector-only hits carry exactly one column, and it
        // is the lane score, never the reciprocal-rank final.
        let bm25Only = try #require(byID[ids[1]])
        #expect(bm25Only.score.vector == 0 && bm25Only.score.bm25 > 0, "BM25-only: one column")
        #expect(bm25Only.score.bm25 != bm25Only.score.final, "BM25-only: the column is not the fused final")
        let vectorOnly = try #require(byID[ids[2]])
        #expect(vectorOnly.score.bm25 == 0 && vectorOnly.score.vector > 0, "vector-only: one column")
        #expect(vectorOnly.score.vector != vectorOnly.score.final, "vector-only: the column is not the fused final")
        // The two-lane drawer holds the reciprocal-rank sum of its two first ranks.
        let two = try #require(byID[ids[0]])
        let wantFinal: Float = 1.0 / (60 + 1) + 1.0 / (60 + 1)
        #expect(abs(two.score.final - wantFinal) < 1e-6,
                "two lanes: final is the RRF sum \(wantFinal), got \(two.score.final)")
    }

    // MARK: - 4. Hybrid has no graph lane

    /// Twin of Rust `hybrid_rrf_does_not_supply_graph_only_candidates`.
    ///
    /// Sixty-five drawers, so at the default frontier of 64 the oldest drawer
    /// falls outside the locus window. A tunnel from the newest drawer reaches
    /// it. The corpus holds the newest drawer only, so the BM25 lane never
    /// supplies the target either: only a graph lane would. Hybrid `.rrf`
    /// returns no such hit and records no graph rank; unionBest, which has the
    /// graph lane, records the target at graph rank 1 (the fixture control).
    @Test("hybrid .rrf never returns a drawer only a tunnel would reach")
    func hybridRrfDoesNotSupplyGraphOnlyCandidates() async throws {
        let (kit, handle) = try await openEstate(owner: "owner-shape-graph")
        let estate = try await kit.estate(for: handle)
        let corpus = try await makeCorpus(kit, handle)
        let query = "queryword"

        // Content strings sort the same way as capture time under the stable
        // locus sort (eventTime DESC, then content DESC): "zz" leads and "0"
        // trails, so the window is the same whether or not captures share a
        // timestamp.
        let target = try await captureDrawer(content: "0 tunnel target", kit: kit, handle: handle)
        var newest = target
        for i in 1..<Self.frontierK {
            newest = try await captureDrawer(content: "doc\(i) filler", kit: kit, handle: handle, now: Self.t0.addingTimeInterval(TimeInterval(i)))
        }
        newest = try await captureDrawer(content: "zz newest queryword", kit: kit, handle: handle, now: Self.t0.addingTimeInterval(TimeInterval(Self.frontierK)))
        try await corpus.indexContent(id: newest.id, now: Self.t0)
        try await kit.registerCorpus(corpus, for: handle)

        let tunnelFrame = TunnelCaptureFrame(
            sourceWing: "shape-room", sourceRoom: "shape-room",
            targetWing: "shape-room", targetRoom: "shape-room",
            label: "shape-graph-link",
            addedBy: "shape-tests",
            sourceDrawerId: newest.id,
            targetDrawerId: target.id,
            kind: .references
        )
        _ = try await estate.capture(tunnelFrame, now: Self.t0.addingTimeInterval(TimeInterval(Self.frontierK + 1)))

        let hybrid = try await kit.recall(handle, request(mode: .hybrid, scoring: .rrf, limit: 10, query: query), now: Self.t0.addingTimeInterval(3_600))
        #expect(!hybrid.hits.isEmpty, "the hybrid recall returns the BM25 candidate")
        #expect(hybrid.hits.first?.id == newest.id, "the newest drawer leads: BM25 rank 1")
        #expect(!hybrid.hits.contains { $0.id == target.id },
                "hybrid has no graph lane, so the tunnel target outside the locus frontier is absent")
        #expect(hybrid.laneRanks[target.id] == nil,
                "no hybrid lane ranked the target (got \(String(describing: hybrid.laneRanks[target.id])))")
        #expect(!hybrid.hits.contains { $0.sources.contains(.locusGraph) }, "no hybrid hit carries locusGraph")
        #expect(hybrid.laneRanks[newest.id]?["locus"] == nil && hybrid.laneRanks[newest.id]?["bm25"] == 1,
                "the newest drawer is BM25 rank 1 and the locus lane ranks nothing under a question (got \(String(describing: hybrid.laneRanks[newest.id])))")

        let union = try await kit.recall(handle, request(mode: .unionBest, scoring: .rrf, limit: 10, query: query), now: Self.t0.addingTimeInterval(3_600))
        #expect(union.laneRanks[target.id]?["graph"] == 1,
                "unionBest records the target at graph rank 1 (got \(String(describing: union.laneRanks[target.id])))")
        #expect(union.laneRanks[target.id]?["locus"] == nil,
                "the target sits outside the 64-wide locus frontier")
    }
}
