// EstateAssociationRuleMiningTests+Apriori.swift
// EstateAssociationRuleMiningTests: Apriori rules from injected audit entries (suite declared in EstateAssociationRuleMiningTests.swift).

import Testing
import Foundation
import SubstrateML
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension EstateAssociationRuleMiningTests {
    // MARK: - Apriori

    /// Inject the canonical am-002 dataset (mirrored from AprioriMining's
    /// conformance vector) via durable audit events so the adapter path
    /// (storage → AuditBridge → RowAttributeView → Apriori) is exercised
    /// end-to-end.
    ///
    /// Dataset (N=5 rows, 5 unique rowIDs), expressed through the three
    /// bitmap columns (bit position p on a column = item value p; the
    /// alphabetical column vocabulary gives adjective=0, operational=1,
    /// provenance=2):
    ///   Rows 0-2: adjective bit 1 AND operational bit 2   (co-occur)
    ///   Row  3:   adjective bit 1 AND provenance bit 3
    ///   Row  4:   provenance bit 3 only
    ///
    /// With minSupport=0.5, minConfidence=0.5:
    ///   RowAttributeView rows:
    ///     rows 0-2: [(0,1),(1,2)]
    ///     row 3:    [(0,1),(2,3)]
    ///     row 4:    [(2,3)]
    ///   {item(0,1)}: 4 rows → support=0.8 ✓
    ///   {item(1,2)}: 3 rows → support=0.6 ✓
    ///   {item(2,3)}: 2 rows → support=0.4 < 0.5 (not frequent)
    ///   {item(0,1), item(1,2)}: 3 rows → support=0.6 ✓
    ///   Rules: (1,2)→(0,1) conf=1.0, lift=1.25; (0,1)→(1,2) conf=0.75, lift=1.25
    @Test("Apriori emits am-002 conformance rules from injected audit entries")
    func aprioriProducesConformanceRules() async throws {
        let (kit, handle) = try await openEstate()

        // Five distinct row IDs for the 5-row dataset.
        let rowIDs = (0..<5).map { _ in UUID() }

        var rows: [AuditFixtureRow] = []
        // Rows 0-2: adjective bit 1 + operational bit 2.
        for i in 0..<3 {
            rows.append(AuditFixtureRow(
                rowID: rowIDs[i], adjective: 1 << 1, operational: 1 << 2,
                hlc: hlc(Int64(i + 1), 0)))
        }
        // Row 3: adjective bit 1 + provenance bit 3.
        rows.append(AuditFixtureRow(
            rowID: rowIDs[3], adjective: 1 << 1, provenance: 1 << 3,
            hlc: hlc(10, 0)))
        // Row 4: provenance bit 3 only.
        rows.append(AuditFixtureRow(
            rowID: rowIDs[4], provenance: 1 << 3, hlc: hlc(20, 0)))

        try await kit.injectAuditEvents(rows, for: handle)

        let thresholds = AprioriThresholds(
            minSupport: 0.5,
            minConfidence: 0.5,
            minLift: 1.0,
            maxK: 2
        )
        let rules = try await kit.mineAprioriRules(estate: handle, thresholds: thresholds)

        // am-002 pattern: 2 rules emitted — (1,2)→(0,1) and (0,1)→(1,2).
        #expect(rules.count == 2, "expected exactly 2 rules (am-002 pattern)")

        // Sorted lift DESC, conf DESC: (1,2)→(0,1) with conf=1.0 comes first.
        let r0 = rules[0]
        #expect(r0.antecedent.count == 1)
        #expect(r0.antecedent[0] == Item(field: 1, value: 2))
        #expect(r0.consequent == Item(field: 0, value: 1))

        let r1 = rules[1]
        #expect(r1.antecedent.count == 1)
        #expect(r1.antecedent[0] == Item(field: 0, value: 1))
        #expect(r1.consequent == Item(field: 1, value: 2))
    }

    @Test("Apriori returns empty for an estate with no audit entries")
    func aprioriEmptyAuditLogReturnsEmpty() async throws {
        let (kit, handle) = try await openEstate()
        // No captures; audit log is empty.
        let thresholds = AprioriThresholds(
            minSupport: 0.1,
            minConfidence: 0.1,
            minLift: 1.0,
            maxK: 2
        )
        let rules = try await kit.mineAprioriRules(estate: handle, thresholds: thresholds)
        #expect(rules.isEmpty)
    }

    @Test("Apriori maxK=3 emits multi-antecedent rules from three co-occurring fields")
    func aprioriMaxK3Rules() async throws {
        let (kit, handle) = try await openEstate()

        // 3 rows with items A, B, C all co-occurring — bit 1 on each of the
        // three columns: A=Item(0,1) adjective, B=Item(1,1) operational,
        // C=Item(2,1) provenance.
        let rowIDs = (0..<4).map { _ in UUID() }
        var rows: [AuditFixtureRow] = []
        for i in 0..<3 {
            rows.append(AuditFixtureRow(
                rowID: rowIDs[i],
                adjective: 1 << 1, operational: 1 << 1, provenance: 1 << 1,
                hlc: hlc(Int64(i + 1), 0)))
        }
        // 1 row with only A and B (breaks C's frequency).
        rows.append(AuditFixtureRow(
            rowID: rowIDs[3], adjective: 1 << 1, operational: 1 << 1,
            hlc: hlc(100, 0)))

        try await kit.injectAuditEvents(rows, for: handle)

        let thresholds = AprioriThresholds(
            minSupport: 0.5,
            minConfidence: 0.5,
            minLift: 1.0,
            maxK: 3
        )
        let rules = try await kit.mineAprioriRules(estate: handle, thresholds: thresholds)

        // Expect at least the two-item antecedent rules from the {A,B,C} itemset.
        let twoAntecedent = rules.filter { $0.antecedent.count == 2 }
        #expect(twoAntecedent.count > 0, "maxK=3 should produce 2-antecedent rules")
    }
}
