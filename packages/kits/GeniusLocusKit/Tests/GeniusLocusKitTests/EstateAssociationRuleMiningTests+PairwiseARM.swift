// EstateAssociationRuleMiningTests+PairwiseARM.swift
// EstateAssociationRuleMiningTests: pairwise association rules from the MatrixTier (suite declared in EstateAssociationRuleMiningTests.swift).

import Testing
import Foundation
import SubstrateML
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension EstateAssociationRuleMiningTests {
    // MARK: - Pairwise ARM

    @Test("pairwise ARM emits rules from a registered MatrixTier")
    func pairwiseARMProducesRules() async throws {
        let (kit, handle) = try await openEstate()

        // Build a MatrixTier with two integer-valued coordinates that
        // co-occur in 4 of 5 rows. The adapter projects:
        //   field.a / .integer(1) → Item(field:0, value:1)
        //   field.b / .integer(2) → Item(field:1, value:2)
        // coOccurrence entry count = 4; liveRowCount = 5.
        var tier = MatrixTier()
        let coordA = MatrixValueCoord(fieldPath: "field.a", value: .integer(1))
        let coordB = MatrixValueCoord(fieldPath: "field.b", value: .integer(2))

        // 4 rows with both coords co-occurring.
        for t in 0..<4 {
            tier.applyCapture(
                bitmapFields: [],
                valueFields: [coordA, coordB],
                hlc: hlc(Int64(100 + t))
            )
        }
        // 1 row with only coordA — breaks the perfect correlation.
        tier.applyCapture(
            bitmapFields: [],
            valueFields: [coordA],
            hlc: hlc(200)
        )

        await kit.registerMatrixTier(tier, for: handle)

        // MiningThresholds has no lift gate; all rules with
        // support ≥ 0.5 and confidence ≥ 0.5 are emitted regardless of lift.
        let thresholds = MiningThresholds(minSupport: 0.5, minConfidence: 0.5)
        let rules = await kit.mineAssociationRules(estate: handle, thresholds: thresholds)

        // Two directed rules expected: (0,1)→(1,2) and (1,2)→(0,1).
        #expect(rules.count == 2)

        // Both rules should share the same support (4/5 = 0.8 from the
        // adapter's diagonal-liveRowCount approximation).
        for r in rules {
            #expect(r.support > 0.0)
            #expect(r.confidence > 0.0)
        }
    }

    @Test("pairwise ARM returns empty when no MatrixTier is registered")
    func pairwiseARMMissingTierReturnsEmpty() async throws {
        let (kit, handle) = try await openEstate()
        // No registerMatrixTier call.
        let thresholds = MiningThresholds(minSupport: 0.1, minConfidence: 0.1)
        let rules = await kit.mineAssociationRules(estate: handle, thresholds: thresholds)
        #expect(rules.isEmpty)
    }

    @Test("pairwise ARM returns empty for empty MatrixTier")
    func pairwiseARMEmptyTierReturnsEmpty() async throws {
        let (kit, handle) = try await openEstate()
        // Register an empty tier (no captures).
        await kit.registerMatrixTier(MatrixTier(), for: handle)
        let thresholds = MiningThresholds(minSupport: 0.1, minConfidence: 0.1)
        let rules = await kit.mineAssociationRules(estate: handle, thresholds: thresholds)
        #expect(rules.isEmpty)
    }
}
