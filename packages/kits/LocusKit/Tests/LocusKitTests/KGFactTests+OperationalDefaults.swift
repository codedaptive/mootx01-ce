// KGFactTests+OperationalDefaults.swift
// The composite operational accessor and zero-default tests of KGFactTests.

import Testing
import Foundation
@testable import LocusKit

extension KGFactTests {

    // MARK: - Composite operational accessor round-trip

    @Test
    func test_operationalBitmap_composite_decodes() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            operationalBitmap: 0x3211,
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.extractorClass == .foundationModel)
        #expect(fact.assertionKind == .inferred)
        #expect(fact.specificity == .specific)
        #expect(fact.confidenceBand == .high)
        #expect(fact.isCanonical)
    }

    // MARK: - Default-zero accessor defaults

    @Test
    func test_operationalBitmap_zero_returnsBaselineCases() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.extractorClass == .manual)
        #expect(fact.assertionKind == .asserted)
        #expect(fact.specificity == .general)
        #expect(fact.confidenceBand == .unknown)
        #expect(!fact.isCanonical)
    }
}
