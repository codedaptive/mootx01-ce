// P11DutyExtractor.swift
// A shaped fact extractor fixture for the canonical-facts consumer tests.

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

actor P11DutyExtractor: FactExtractor, ShapedFactExtractor {
    nonisolated let spec: FactExtractorModelSpec
    let rejectAll: Bool
    init(modelID: String = "canonical-test", rejectAll: Bool = false) {
        self.rejectAll = rejectAll
        spec = FactExtractorModelSpec(providerID: "p11-fixture", modelID: modelID,
            modelVersion: "1", schemaVersion: "canonical-facts-v1", extractorKind: .specializedModel,
            maximumInputCharacters: 12_000, maximumFactsPerSource: 8)
    }

    nonisolated func shapeCapabilities() -> [FactShapeCapability] {
        [.init(shapeIDs: FactShapeCatalog.shapes.map(\.id), languages: ["en"], textOnly: true,
            maximumInputTokens: 1024, supportedAssertionKinds: [.asserted], templateAdapterID: "p11-test")]
    }

    private func candidates(_ text: String) -> [FactCandidate] {
        if text.hasPrefix("Jacke works at Acme.") && text.contains("February 30") {
            return [.init(subject: "Jacke", predicate: "works_at", object: "Acme",
                evidenceQuote: "Jacke works at Acme.", confidence: 0.99),
                .init(subject: "Lee", predicate: "birthday_on", object: "February 30, 1988",
                evidenceQuote: "Lee's birthday is February 30, 1988.", confidence: 0.99)]
        }
        if text == "Jack's birthday is June 20." {
            return [.init(subject: "Jack", predicate: "birthday_on", object: "June 20",
                evidenceQuote: text, confidence: 0.99)]
        }
        if text == "Jacke works at Northstar." || text == "Jacke works at Acme." {
            let employer = text.contains("Northstar") ? "Northstar" : "Acme"
            return [.init(subject: "Jacke", predicate: "works_at", object: employer,
                evidenceQuote: text, confidence: 0.99)]
        }
        if text.contains("February 30") {
            return [.init(subject: "Lee", predicate: "birthday_on", object: "February 30, 1988",
                evidenceQuote: text, confidence: 0.99)]
        }
        if text == "Hello there." { return [] }
        return []
    }

    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        .init(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
            modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
            candidates: candidates(request.sourceText))
    }

    func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        let response = try await extract(request.request)
        let normalized = response.candidates.compactMap { candidate -> ShapedFactCandidate? in
            guard !rejectAll else { return nil }
            guard case .accepted(let value) = CanonicalFactNormalizer.normalize(CanonicalFactInput(candidate: candidate)) else {
                return nil
            }
            return ShapedFactCandidate(candidate: candidate, canonicalValue: value)
        }
        let invalidDate = request.request.sourceText.contains("February 30") || rejectAll
        let acceptedResponse = FactExtractionResponse(sourceDigest: response.sourceDigest,
            providerID: response.providerID, modelID: response.modelID, modelVersion: response.modelVersion,
            schemaVersion: response.schemaVersion, candidates: normalized.map(\.candidate))
        return ShapedFactResult(response: acceptedResponse, canonicalCandidates: normalized,
            coverage: FactShapeCoverage(requestedShapeIDs: request.shapeIDs,
                coveredSpansByShape: Dictionary(uniqueKeysWithValues: request.shapeIDs.map {
                    ($0, request.request.eligibleSourceSpans)
                }), complete: true),
            rejectedReasons: invalidDate ? ["invalidCalendarValue"] : [],
            outcome: normalized.isEmpty ? (invalidDate ? .rejected : .completeEmpty) : .completeWithResults)
    }
}
