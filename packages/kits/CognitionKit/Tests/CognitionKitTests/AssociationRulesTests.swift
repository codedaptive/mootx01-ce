// AssociationRulesTests.swift
//
// Tests for AssociationRules over recalled drawers and AprioriRules over audit data.
// The AprioriRules, exemplar and label-overflow tests are in
// AssociationRulesTests+AprioriRules.swift, AssociationRulesTests+Exemplars.swift
// and AssociationRulesTests+LabelOverflow.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("AssociationRulesTests")
struct AssociationRulesTests {

    // MARK: - Tests

    // CK-AR-1: empty estate — no drawers recalled, no rules.
    @Test("empty estate yields no rules")
    func emptyEstateYieldsNoRules() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [] })
        let input = AssociationRules.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            thresholds: .init(minSupport: 0.0, minConfidence: 0.0),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await AssociationRules().run(
            input: input, estate: handle, reads: fake)
        #expect(out.rules.isEmpty)
        #expect(out.drawerCount == 0)
        // The input's instant reaches the recall: the fake's now-form call line.
        let recalls = await fake.calls.filter { $0.hasPrefix("recall(frame):") }
        #expect(recalls.count == 1)
        #expect(recalls.allSatisfy { $0.hasSuffix(" now: 1700000000.0") })
    }

    // CK-AR-2: two rooms captured together repeatedly produce a rule.
    //
    // 4 drawers in room "study" with kind prose + channel typed.
    // 4 drawers in room "work" with kind code + channel voiced.
    // Labels include room:study, kind:prose, channel:typed and
    // room:work, kind:code, channel:voiced. Co-occurring labels
    // within each drawer should produce high-confidence rules.
    @Test("co-occurring labels produce rules above threshold")
    func coOccurringLabelsProduceRules() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<4).flatMap { i in
            [makeCategorizedTestDrawer(2 * i, room: "study"),
             makeCategorizedTestDrawer(2 * i + 1, room: "work", kind: .code, channel: .voiced)]
        }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = AssociationRules.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            thresholds: .init(minSupport: 0.2, minConfidence: 0.5),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await AssociationRules().run(
            input: input, estate: handle, reads: fake)

        // Rules exist — the two regimes have high internal co-occurrence.
        #expect(!out.rules.isEmpty)
        #expect(out.drawerCount == 8)

        // Every rule names both antecedent and consequent as string labels.
        for rule in out.rules {
            #expect(!rule.antecedent.isEmpty)
            #expect(!rule.consequent.isEmpty)
            #expect(rule.support > 0)
            #expect(rule.confidence > 0)
        }
    }

    // CK-AR-4: capability gate fires — the recipe declares .associationRuleMining
    // and verifyCapabilities correctly rejects when that capability is absent.
    @Test("capability declaration is associationRuleMining")
    func capabilityDeclaration() {
        let recipe = AssociationRules()
        #expect(recipe.requiredCapabilities == [.associationRuleMining])
        // The gate correctly rejects a host that does not supply this capability.
        #expect(throws: RecipeError.missingCapability(.associationRuleMining)) {
            try verifyCapabilities(
                required: recipe.requiredCapabilities,
                available: [.hybridRecall])
        }
    }

    // CK-AR-5: determinism — same recalled set yields identical rules.
    @Test("two runs on the same estate produce identical rules")
    func rulesAreDeterministic() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<3).map { makeCategorizedTestDrawer($0, room: "study") }
            + (3..<6).map { makeCategorizedTestDrawer($0, room: "work", kind: .code, channel: .voiced) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = AssociationRules.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            thresholds: .init(minSupport: 0.0, minConfidence: 0.0),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let first = try await AssociationRules().run(input: input, estate: handle, reads: fake)
        let second = try await AssociationRules().run(input: input, estate: handle, reads: fake)

        #expect(first.rules.count == second.rules.count)
        for (a, b) in zip(first.rules, second.rules) {
            #expect(a.antecedent == b.antecedent)
            #expect(a.consequent == b.consequent)
        }
    }
}
