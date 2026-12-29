// KGFactTests+Provisional.swift
// The isProvisional (bit 15) tests of KGFactTests.

import Testing
import Foundation
@testable import LocusKit

extension KGFactTests {

    // MARK: - isProvisional (bit 15, contract 2.0.0 C17)

    private func provisionalFact(_ bitmap: Int64) -> KGFact {
        KGFact(subject: "s", predicate: "p", object: "o", sourceDrawerID: "d",
               operationalBitmap: bitmap, filedAt: Date(timeIntervalSince1970: 0))
    }

    @Test
    func test_isProvisional_defaultsToFalse() {
        #expect(!provisionalFact(0).isProvisional, "a manual fact and every pre-existing fact read accepted")
    }

    @Test
    func test_isProvisional_isTrue_whenBit15Set() {
        let fact = provisionalFact(KGFact.provisionalMask)
        #expect(fact.isProvisional)
        #expect(KGFact.provisionalMask == 1 << KGFact.provisionalBit && KGFact.provisionalBit == 15)
        #expect(!provisionalFact(1 << 14).isProvisional, "bit 14 (factVectorsIndexed) never reads provisional")
        #expect(!fact.isCanonical && fact.confidenceBand == .unknown && fact.extractorClass == .manual)
    }

    @Test
    func test_isProvisional_clearingBit15_leavesEveryOtherBit() {
        // Every assigned axis set (bits 0-13) and bit 14 (factVectorsIndexed), plus bit 15.
        let others: Int64 = (2 << 0) | (1 << 4) | (4 << 7) | (6 << 10) | (1 << 13) | (1 << 14)
        let provisional = provisionalFact(others | KGFact.provisionalMask)
        let accepted = provisionalFact(provisional.operationalBitmap & ~KGFact.provisionalMask)
        #expect(provisional.isProvisional && !accepted.isProvisional)
        #expect(accepted.operationalBitmap == others)
        #expect(accepted.extractorClass == .specializedModel && accepted.assertionKind == .inferred)
        #expect(accepted.specificity == .specific && accepted.confidenceBand == .certain && accepted.isCanonical)
        #expect(!provisionalFact(others).isProvisional, "bits 0-14 set never read provisional")
    }

    @Test
    func test_isProvisional_survivesCodableRoundTrip() throws {
        let fact = provisionalFact((4 << 10) | KGFact.provisionalMask)
        let decoded = try JSONDecoder().decode(KGFact.self, from: JSONEncoder().encode(fact))
        #expect(decoded.isProvisional && decoded.operationalBitmap == fact.operationalBitmap)
    }
}
