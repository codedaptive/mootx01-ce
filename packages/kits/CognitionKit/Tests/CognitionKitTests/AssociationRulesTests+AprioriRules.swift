// AssociationRulesTests+AprioriRules.swift
//
// AssociationRulesTests: the AprioriRules recipe over GeniusLocusKit's mined
// audit-log rules (empty estate, forwarding, quiesced refusal, capability).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
@testable import CognitionKit
import CognitionKitTestSupport

// MARK: - AprioriRules recipe tests

extension AssociationRulesTests {

    // CK-AP-1: empty estate produces no Apriori rules — verifies recipe
    // wiring (capability check, the mineAprioriRules read, empty-return path).
    // The fake read returns no rules, as for a fresh estate's empty audit log.
    @Test("AprioriRules recipe returns empty on fresh estate")
    func aprioriRulesEmptyEstate() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake()
        await fake.scriptMineAprioriRules { _, _ in [] }
        let input = AprioriRules.Input(
            thresholds: AprioriThresholds(
                minSupport: 0.5,
                minConfidence: 0.5,
                minLift: 1.0,
                maxK: 2
            )
        )
        let out = try await AprioriRules().run(input: input, estate: handle, reads: fake)
        #expect(out.rules.isEmpty,
                "fresh estate has no audit entries and no Apriori rules")
    }

    // CK-AP-3: the recipe surfaces a non-empty mined rule set unchanged and in
    // order. Apriori mining is GeniusLocusKit's (`mineAprioriRules` replays the
    // audit log and runs SubstrateML's engine), so the recipe's own behaviour is
    // to forward the caller's thresholds and return GLK's rules as they come.
    // The scripted list is the rule set the engine mines from five transactions
    // over items A = (1,2) < B = (3,4) < C = (5,6), with each metric written as
    // its exact decimal; the engine's Double arithmetic can differ in the last
    // bits (leverage 0.07999999999999996, conviction 0.7999999999999998). The
    // test checks forwarding, not the engine's arithmetic:
    //   {A,B} {A,B,C} {A,C} {A,C} {C}; n = 5
    //   counts: A 4, B 2, C 4, AB 2, AC 3, BC 1, ABC 1
    // At minSupport 0.4 (count >= 2) the frequent sets are A, B, C, AB, AC.
    //   B -> A: support 2/5 = 0.4, confidence 2/2 = 1, lift 2*5/(2*4) = 1.25,
    //           leverage 0.4 - 0.4*0.8 = 0.08, conviction infinite
    //   A -> B: support 0.4, confidence 2/4 = 0.5, lift 1.25, leverage 0.08,
    //           conviction (1 - 0.4)/(1 - 0.5) = 1.2
    //   A -> C: support 3/5 = 0.6, confidence 3/4 = 0.75, lift 3*5/(4*4) = 0.9375,
    //           leverage 0.6 - 0.8*0.8 = -0.04, conviction (1 - 0.8)/(1 - 0.75) = 0.8
    //   C -> A: the same metrics as A -> C
    // All pass minConfidence 0.5 and minLift 0.9. GLK's order (lift, then
    // confidence, then evidence descending, then antecedent and consequent
    // ascending) is B->A, A->B, A->C, C->A. Sorting by support would put A->C
    // first and sorting by confidence would move A->B last, so a recipe that
    // re-sorted or dropped rules fails. The Rust twin is
    // `apriori_rules_surfaces_mined_rules_unchanged`; with no read seam it
    // compares the recipe with GLK's own mining on a live in-memory estate.
    @Test("AprioriRules surfaces GLK's mined rules unchanged and in order")
    func aprioriRulesSurfacesMinedRulesUnchanged() async throws {
        let thresholds = AprioriThresholds(minSupport: 0.4, minConfidence: 0.5, minLift: 0.9, maxK: 3)
        typealias Item = SubstrateML.Item
        let a = Item(field: 1, value: 2), b = Item(field: 3, value: 4), c = Item(field: 5, value: 6)
        let mined = [
            AprioriRule(antecedent: [b], consequent: a, support: 0.4, confidence: 1.0, lift: 1.25,
                        conviction: .infinity, leverage: 0.08, evidenceCount: 2),
            AprioriRule(antecedent: [a], consequent: b, support: 0.4, confidence: 0.5, lift: 1.25,
                        conviction: 1.2, leverage: 0.08, evidenceCount: 2),
            AprioriRule(antecedent: [a], consequent: c, support: 0.6, confidence: 0.75, lift: 0.9375,
                        conviction: 0.8, leverage: -0.04, evidenceCount: 3),
            AprioriRule(antecedent: [c], consequent: a, support: 0.6, confidence: 0.75, lift: 0.9375,
                        conviction: 0.8, leverage: -0.04, evidenceCount: 3),
        ]
        let fake = RecipeEstateReadsFake()
        await fake.scriptMineAprioriRules { _, asked in asked == thresholds ? mined : [] }

        let out = try await AprioriRules().run(
            input: AprioriRules.Input(thresholds: thresholds), estate: makeTestHandle(), reads: fake)

        #expect(out.rules == mined)
    }

    // CK-AP-4, S-683: Rust twin `apriori_rules_quiesced_mine_is_error_not_empty_rules`
    // in rust/tests/integration/apriori_rules_quiesced.rs wraps the refusal as
    // SubstrateError "mine_apriori_rules".
    @Test("AprioriRules propagates a quiesced mine instead of returning empty rules")
    func aprioriRulesQuiescedMineIsErrorNotEmptyRules() async {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake()
        await fake.scriptMineAprioriRules { _, _ in
            throw GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)
        }

        await #expect(throws: GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)) {
            _ = try await AprioriRules().run(
                input: AprioriRules.Input(thresholds: .init(minSupport: 0.5, minConfidence: 0.5)),
                estate: handle, reads: fake)
        }
        let calls = await fake.calls
        #expect(calls.filter { $0.hasPrefix("mineAprioriRules:") }.count == 1)
    }

    // CK-AP-2: recipe has the expected capability gate.
    @Test("AprioriRules capability declaration is associationRuleMining")
    func aprioriCapabilityDeclaration() {
        let recipe = AprioriRules()
        #expect(recipe.requiredCapabilities == [.associationRuleMining])
        #expect(throws: RecipeError.missingCapability(.associationRuleMining)) {
            try verifyCapabilities(
                required: recipe.requiredCapabilities,
                available: [.hybridRecall])
        }
    }
}
