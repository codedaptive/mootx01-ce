// KGFactTests+RawValues.swift
// The raw-value tests of the KG operational enums in KGFactTests:
// extractor class, assertion kind, specificity, confidence band.

import Testing
import Foundation
@testable import LocusKit

extension KGFactTests {

    // MARK: - KGExtractorClass — bits 0–3, contiguous

    @Test
    func test_KGExtractorClass_rawValues() {
        #expect(KGExtractorClass.manual.rawValue == 0)
        #expect(KGExtractorClass.foundationModel.rawValue == 1)
        #expect(KGExtractorClass.specializedModel.rawValue == 2)
        #expect(KGExtractorClass.rulesBased.rawValue == 3)
        #expect(KGExtractorClass.importedKG.rawValue == 4)
        #expect(KGExtractorClass.federated.rawValue == 5)
    }

    // MARK: - KGAssertionKind — bits 4–6, contiguous

    @Test
    func test_KGAssertionKind_rawValues() {
        #expect(KGAssertionKind.asserted.rawValue == 0)
        #expect(KGAssertionKind.inferred.rawValue == 1)
        #expect(KGAssertionKind.hypothesized.rawValue == 2)
        #expect(KGAssertionKind.contradicted.rawValue == 3)
    }

    // MARK: - KGSpecificity — bits 7–9, scale-gapped

    @Test
    func test_KGSpecificity_rawValues() {
        #expect(KGSpecificity.general.rawValue == 0)
        #expect(KGSpecificity.domain.rawValue == 2)
        #expect(KGSpecificity.specific.rawValue == 4)
        #expect(KGSpecificity.instance.rawValue == 6)
    }

    @Test
    func test_KGSpecificity_scaleGapSentinels_areNil() {
        #expect(KGSpecificity(rawValue: 1) == nil)
        #expect(KGSpecificity(rawValue: 3) == nil)
        #expect(KGSpecificity(rawValue: 5) == nil)
    }

    // MARK: - KGConfidenceBand — bits 10–12, scale-gapped

    @Test
    func test_KGConfidenceBand_rawValues() {
        #expect(KGConfidenceBand.unknown.rawValue == 0)
        #expect(KGConfidenceBand.low.rawValue == 1)
        #expect(KGConfidenceBand.medium.rawValue == 2)
        #expect(KGConfidenceBand.high.rawValue == 4)
        #expect(KGConfidenceBand.certain.rawValue == 6)
    }

    @Test
    func test_KGConfidenceBand_scaleGapSentinels_areNil() {
        #expect(KGConfidenceBand(rawValue: 3) == nil)
        #expect(KGConfidenceBand(rawValue: 5) == nil)
    }
}
