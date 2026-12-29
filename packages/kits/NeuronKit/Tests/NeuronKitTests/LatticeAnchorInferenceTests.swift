// LatticeAnchorInferenceTests.swift
//
// Peer to `Sources/NeuronKit/LatticeAnchorInference.swift`: the
// `LatticeAnchorInference` value type, its provenance-aligned raw
// values, and the `NeuronKit.inferLatticeAnchor` entry point. Mapping
// tests inject anchors without loading the FDC lookup artifacts.

import EideticLib
import Foundation
import Testing
@testable import NeuronKit

@Suite("LatticeAnchorInference")
struct LatticeAnchorInferenceTests {

    @Test("inference round-trips through Codable")
    func inferenceRoundTrip() throws {
        let inference = LatticeAnchorInference(
            code: "004.42",
            wikidataQID: "Q21198",
            confidence: AnchorConfidence.medium.rawValue,
            enrichmentStatusBits: EnrichmentStatus.qidCompleted.rawValue,
            pipelineMode: .deterministicReference
        )

        let data = try JSONEncoder().encode(inference)
        let decoded = try JSONDecoder().decode(LatticeAnchorInference.self, from: data)

        #expect(decoded == inference)
    }

    @Test("confidence levels match provenance field values")
    func confidenceLevelsMatchProvenanceFieldValues() {
        #expect(AnchorConfidence.null.rawValue == 0)
        #expect(AnchorConfidence.low.rawValue == 16)
        #expect(AnchorConfidence.medium.rawValue == 32)
        #expect(AnchorConfidence.high.rawValue == 48)
        #expect(AnchorConfidence.verified.rawValue == 56)
    }

    @Test("enrichment status values match cookbook § 2.5")
    func enrichmentStatusValuesMatchCookbookSection2_5() {
        #expect(EnrichmentStatus.none.rawValue == 0)
        #expect(EnrichmentStatus.qidPending.rawValue == 1)
        #expect(EnrichmentStatus.qidCompleted.rawValue == 2)
        #expect(EnrichmentStatus.closureCached.rawValue == 3)
    }
}

@Suite("inferLatticeAnchor")
struct InferLatticeAnchorTests {

    @Test("nonsense term produces qidPending via the 000 sentinel")
    func nonsenseTermProducesQidPendingViaThe000Sentinel() {
        // The nonempty "000" sentinel with no Q-ID must map to qidPending,
        // not the empty-code status none, independently of FDC classification.
        let inference = NeuronKit.inferLatticeAnchor(
            "zxcvqwertyasdfgh qwertyzxcvb",
            anchorLookup: { _ in
                Anchor(code: "000", wikidataQID: nil, confidence: 32, dataVersion: "test")
            }
        )
        #expect(inference.code == "000")
        #expect(inference.wikidataQID == nil)
        #expect(inference.enrichmentStatusBits == EnrichmentStatus.qidPending.rawValue)
    }

    @Test
    func injectedQidMapsToQidCompleted() {
        let inference = NeuronKit.inferLatticeAnchor("any term", anchorLookup: { _ in
            Anchor(code: "004.42", wikidataQID: "Q21198", confidence: 32, dataVersion: "test")
        })
        #expect(inference.wikidataQID == "Q21198")
        #expect(inference.enrichmentStatusBits == EnrichmentStatus.qidCompleted.rawValue)

        let empty = NeuronKit.inferLatticeAnchor("any term", anchorLookup: { _ in
            Anchor(code: "", wikidataQID: "Q21198", confidence: 0, dataVersion: "test")
        })
        #expect(empty.enrichmentStatusBits == EnrichmentStatus.none.rawValue)
    }

    @Test("inference carries the current pipeline mode")
    func inferenceCarriesCurrentPipelineMode() {
        let inference = NeuronKit.inferLatticeAnchor(
            "any term",
            anchorLookup: { _ in
                Anchor(code: "000", wikidataQID: nil, confidence: 32, dataVersion: "test")
            }
        )
        #expect(inference.pipelineMode == NeuronKit.linguisticPipelineMode)
    }
}
