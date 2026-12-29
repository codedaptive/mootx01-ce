// KGFactTests+UnknownRawFallbacks.swift
// The unknown-raw fallback and isCanonical tests of KGFactTests.

import Testing
import Foundation
@testable import LocusKit

extension KGFactTests {

    // MARK: - Unknown raw value falls back to zero case

    @Test
    func test_extractorClass_unknownRawFallsBackToManual() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            operationalBitmap: 0xF,
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.extractorClass == .manual,
                "raw 15 is outside the v1 case set; accessor must default to .manual")
    }

    @Test
    func test_specificity_scaleGapRaw_fallsBackToGeneral() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            operationalBitmap: Int64(1 << 7),
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.specificity == .general,
                "scale-gap sentinel raw 1 must fall back to .general")
    }

    @Test
    func test_confidenceBand_scaleGapRaw_fallsBackToUnknown() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            operationalBitmap: Int64(3 << 10),
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.confidenceBand == .unknown,
                "scale-gap sentinel raw 3 must fall back to .unknown")
    }

    @Test
    func test_isCanonical_isFalse_whenBit13Unset() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            operationalBitmap: 0x1FFF,
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(!fact.isCanonical,
                "every bit below 13 set but bit 13 clear must read isCanonical=false")
    }

    @Test
    func test_isCanonical_isTrue_whenOnlyBit13Set() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            operationalBitmap: Int64(1 << 13),
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.isCanonical,
                "bit 13 alone must read isCanonical=true with all other axes at baseline")
        #expect(fact.extractorClass == .manual)
        #expect(fact.assertionKind == .asserted)
        #expect(fact.specificity == .general)
        #expect(fact.confidenceBand == .unknown)
    }
}
