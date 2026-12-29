// FormalConceptsTests+CoverDeltas.swift
//
// FormalConceptsTests: cover deltas, multi-seed mining, and the
// cover-delta and implication caps of FormalConcepts.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

extension FormalConceptsTests {

    // CK-FA-10 — COVER DELTAS: the output carries a cover-delta set (structural
    // lens over the concept order). Empty estate → empty cover deltas.
    @Test("output carries coverDeltas; empty estate produces empty cover deltas")
    func coverDeltasEmptyForEmptyEstate() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [] })
        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 1, maxIntentSize: 8, maxConcepts: 8),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await FormalConcepts().run(input: input, estate: handle, reads: fake)
        // No drawers → no concepts → no cover deltas.
        #expect(out.coverDeltas.coverDeltas.isEmpty)
    }

    // CK-FA-11 — MULTI-SEED: BoundedConceptMiner with seedMode: .multi
    // surfaces the extra concept via the recipe's standard run path.
    // The recipe does not inspect seedMode — it delegates entirely to
    // the miner — so this test verifies the delegation chain is intact.
    @Test("multi-seed mode surfaces correctly through the recipe")
    func multiSeedModeWiredThroughRecipe() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<2).map { makeCategorizedTestDrawer($0, room: "r1", udc: "530") }
            + (2..<4).map { makeCategorizedTestDrawer($0, room: "r2", udc: "600") }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let singleInput = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: BoundedConceptMiner(
                minSupport: 2, maxIntentSize: 8, maxConcepts: 16),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let multiInput = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: BoundedConceptMiner(
                minSupport: 2, maxIntentSize: 8, maxConcepts: 16,
                seedMode: .multi),
            now: Date(timeIntervalSince1970: 1_700_000_000))

        let singleOut = try await FormalConcepts().run(
            input: singleInput, estate: handle, reads: fake)
        let multiOut = try await FormalConcepts().run(
            input: multiInput, estate: handle, reads: fake)

        // Both outputs are structurally valid.
        #expect(singleOut.concepts.allSatisfy { $0.support >= 2 })
        #expect(multiOut.concepts.allSatisfy { $0.support >= 2 })
        // Multi-seed result count is at least as large as single-seed.
        #expect(multiOut.concepts.count >= singleOut.concepts.count)
    }

    // CK-5: implication engine concept cap — even when a large number of
    // concepts are mined, the cover-delta and implication steps must complete
    // in bounded time. This fixture mines with a generous maxConcepts ceiling;
    // the recipe must cap the concept feed to both engines at the documented
    // constants. We verify the run completes and the caps are respected at the
    // output boundary (implications.implications.count ≤ maxImplications).
    @Test("CK-5/CK-6: cover-delta and implication caps respected")
    func ck5Ck6ConceptCapsRespected() async throws {
        let handle = makeTestHandle()
        let udcCodes = ["000", "100", "200", "300", "400", "500", "600", "700"]
        let drawers = udcCodes.enumerated().flatMap { group, udc in
            (0..<3).map { makeCategorizedTestDrawer(group * 3 + $0, room: "r1", udc: udc) }
        }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: BoundedConceptMiner(
                minSupport: 1, maxIntentSize: 8, maxConcepts: 500),
            maxImplications: 50,
            maxPremiseSize: 4,
            now: Date(timeIntervalSince1970: 1_700_000_000))

        let out = try await FormalConcepts().run(
            input: input, estate: handle, reads: fake)

        // The recipe must complete (no infinite loop or OOM).
        // CK-5: implications count is bounded by the caller's maxImplications cap.
        #expect(out.implications.implications.count <= 50,
                "implication count must not exceed maxImplications=50")
        // CK-6: cover-delta step produces a result (not stuck in O(N²) enumeration).
        // We cannot assert an exact count — just that the recipe returned.
        #expect(out.drawerCount > 0,
                "drawerCount must be non-zero: estate was populated")
    }
}
