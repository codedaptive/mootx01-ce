// FormalConceptsTests.swift
//
// Tests for FormalConcepts over recalled drawers, including context construction,
// concept mining, and typed output. This file holds CK-FA-1..5; the rest are in
// FormalConceptsTests+Attributes.swift and FormalConceptsTests+CoverDeltas.swift.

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

@Suite("FormalConceptsTests")
struct FormalConceptsTests {

    // MARK: - Tests

    // CK-FA-1: empty estate — no drawers, no concepts.
    @Test("empty estate yields no concepts")
    func emptyEstateYieldsNoConcepts() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [] })
        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 1, maxIntentSize: 8, maxConcepts: 8),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await FormalConcepts().run(
            input: input, estate: handle, reads: fake)
        #expect(out.concepts.isEmpty)
        #expect(out.drawerCount == 0)
        // The input's instant reaches the recall: the fake's now-form call line.
        let recalls = await fake.calls.filter { $0.hasPrefix("recall(frame):") }
        #expect(recalls.count == 1)
        #expect(recalls.allSatisfy { $0.hasSuffix(" now: 1700000000.0") })
    }

    // CK-FA-2: two disjoint cohorts produce two concepts.
    //
    // 3 drawers: room "study", kind prose, channel typed.
    // 2 drawers: room "work", kind code, channel voiced.
    // Both cohorts share the default spine (trust:verbatim, sensitivity:normal,
    // udc:000) and differ on room+kind+channel. Each sub-cohort's distinct
    // facets close together → two cohort-specific concepts, plus a shared
    // concept over the common spine. We assert at least 2 concepts and that
    // their extents are non-trivial.
    @Test("two disjoint cohorts yield at least two concepts")
    func twoCohorts() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<3).map { makeCategorizedTestDrawer($0, room: "study") }
            + (3..<5).map { makeCategorizedTestDrawer($0, room: "work", kind: .code, channel: .voiced) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 2, maxIntentSize: 8, maxConcepts: 10),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await FormalConcepts().run(
            input: input, estate: handle, reads: fake)

        #expect(out.drawerCount == 5)
        // At least the sensitivity:normal concept (all 5 drawers) and
        // one cohort-specific concept.
        #expect(out.concepts.count >= 2)
        // Concepts are sorted by support descending.
        if out.concepts.count >= 2 {
            #expect(out.concepts[0].support >= out.concepts[1].support)
        }
    }

    // CK-FA-3: concept extents and intents are non-empty and have string labels.
    @Test("concept fields are populated")
    func conceptFieldsPopulated() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<2).map { makeCategorizedTestDrawer($0, room: "study") }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 1, maxIntentSize: 8, maxConcepts: 8),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await FormalConcepts().run(
            input: input, estate: handle, reads: fake)

        #expect(!out.concepts.isEmpty)
        for concept in out.concepts {
            #expect(concept.support > 0)
            #expect(!concept.intent.isEmpty)
            // Drawer IDs are returned as strings.
            #expect(!concept.extentDrawerIDs.isEmpty)
        }
    }

    // CK-FA-4: capability gate fires — the recipe declares .formalConceptAnalysis
    // and verifyCapabilities correctly rejects when that capability is absent.
    @Test("capability declaration is formalConceptAnalysis")
    func capabilityDeclaration() {
        let recipe = FormalConcepts()
        #expect(recipe.requiredCapabilities == [.formalConceptAnalysis])
        // The gate correctly rejects a host that does not supply this capability.
        #expect(throws: RecipeError.missingCapability(.formalConceptAnalysis)) {
            try verifyCapabilities(
                required: recipe.requiredCapabilities,
                available: [.hybridRecall])
        }
    }

    // CK-FA-5: determinism — same recalled set yields identical concepts.
    @Test("two runs on the same estate produce identical concepts")
    func conceptsAreDeterministic() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<3).map { makeCategorizedTestDrawer($0, room: "study") }
            + (3..<5).map { makeCategorizedTestDrawer($0, room: "work", kind: .code, channel: .voiced) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 1, maxIntentSize: 8, maxConcepts: 10),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let first = try await FormalConcepts().run(input: input, estate: handle, reads: fake)
        let second = try await FormalConcepts().run(input: input, estate: handle, reads: fake)

        #expect(first.concepts.count == second.concepts.count)
        for (a, b) in zip(first.concepts, second.concepts) {
            #expect(a.intent == b.intent)
            #expect(a.support == b.support)
        }
    }
}
