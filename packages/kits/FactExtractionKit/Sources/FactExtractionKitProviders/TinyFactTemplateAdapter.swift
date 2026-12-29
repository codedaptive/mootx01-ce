import FactExtractionKit
import Foundation

/// The shape-specific NuExtract JSON boundary. It does not own a model or a
/// worker: the activated provider supplies the generation closure, keeping
/// generation inside the same native/runtime path as ordinary extraction.
public struct TinyFactTemplateAdapter: ShapedFactExtractor {
    public let spec: FactExtractorModelSpec
    private let generate: @Sendable (String, FactWorkBudget) async throws -> String

    public init(spec: FactExtractorModelSpec,
                generate: @escaping @Sendable (String, FactWorkBudget) async throws -> String) {
        self.spec = spec
        self.generate = generate
    }

    public func shapeCapabilities() -> [FactShapeCapability] {
        [.init(shapeIDs: FactShapeCatalog.shapes.map(\.id), languages: ["en"], textOnly: true,
               maximumInputTokens: 6144, supportedAssertionKinds: [.asserted],
               templateAdapterID: "tiny-fact-values-v8-source-attribution-v1-calendar-v2-full-clause-v1")]
    }

    public func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        guard request.request.sourceText.unicodeScalars.count <= spec.maximumInputCharacters,
              request.workBudget.maximumInputTokens > 0, request.workBudget.maximumChunks > 0,
              request.workBudget.maximumFacts > 0,
              request.workBudget.maximumFacts <= request.request.maximumFacts,
              request.request.maximumFacts <= spec.maximumFactsPerSource else {
            throw FactExtractionError.invalidRequest("shaped request exceeds its work budget")
        }
        let shapeIDs = request.shapeIDs.isEmpty ? FactShapeCatalog.shapes.map(\.id) : request.shapeIDs
        guard Set(shapeIDs).count == shapeIDs.count,
              shapeIDs.allSatisfy({ FactShapeCatalog.shape(id: $0) != nil }) else {
            throw FactExtractionError.invalidRequest("requested shape is absent or duplicated")
        }
        // Keep the combined Tiny recipe. Expand once only when the
        // native host or parser reports a bounded capacity failure; rejection is
        // not an excuse to regenerate until a preferred answer appears.
        var groups = [shapeIDs], index = 0, expanded = false
        var accepted: [Parsed] = [], rejected: [String] = [], missing: Set<String> = []
        while index < groups.count {
            try Task.checkCancellation()
            if let deadline = request.workBudget.deadlineUnixMilliseconds,
               UnixMilliseconds.from(Date()) >= deadline {
                throw FactExtractionError.timedOut("Tiny shape-group deadline exhausted")
            }
            do {
                let ids = groups[index]
                let prompt = try Self.render(catalogID: request.catalogID, shapeIDs: ids,
                    sourceText: request.request.sourceText, attribution: request.attribution,
                    sourceContext: request.sourceContext, languageHint: request.languageHint)
                let raw = try await generate(prompt, request.workBudget)
                if let deadline = request.workBudget.deadlineUnixMilliseconds,
                   UnixMilliseconds.from(Date()) >= deadline {
                    throw FactExtractionError.timedOut("Tiny shape-group deadline exhausted")
                }
                let predicates = Set(ids.flatMap { FactShapeCatalog.shape(id: $0)?.predicates ?? [] })
                let group = try Self.parse(raw, predicates: predicates,
                    maximum: request.workBudget.maximumFacts - accepted.count, request: request)
                accepted.append(contentsOf: group.accepted)
                rejected.append(contentsOf: group.rejected)
                missing.formUnion(group.missing)
                index += 1
            } catch FactExtractionError.needsSubdivision(_) where !expanded && shapeIDs.count > 1 {
                let requested = Set(shapeIDs)
                groups = FactShapeCatalog.shapes.filter { requested.contains($0.id) }.map { [$0.id] }
                expanded = true
            }
        }
        let parsed = ParsedBatch(accepted: accepted, rejected: rejected, missing: missing)
        let candidates = parsed.accepted.map(\.candidate)
        let response = FactExtractionResponse(sourceDigest: request.request.sourceDigest,
            providerID: spec.providerID, modelID: spec.modelID, modelVersion: spec.modelVersion,
            schemaVersion: spec.schemaVersion, candidates: candidates)
        let source = request.request.sourceText
        let localRequest = FactExtractionRequest(sourceID: request.request.sourceID,
            sourceDigest: request.request.sourceDigest, sourceText: source,
            eligibleSourceSpans: [.init(start: 0, end: source.unicodeScalars.count,
                startUTF8Byte: 0, endUTF8Byte: source.utf8.count)],
            maximumFacts: request.request.maximumFacts)
        let grounding = FactGroundingValidator.validate(response: response, request: localRequest,
            originalSource: request.request.sourceText, expectedSpec: spec,
            sourceSpan: request.request.eligibleSourceSpans.first)
        let canonicalByKey = Dictionary(uniqueKeysWithValues: parsed.accepted.map {
            (Self.identity($0.candidate.subject, $0.candidate.predicate, $0.candidate.object,
                           $0.candidate.evidenceQuote), $0.canonical)
        })
        let canonicalCandidates = grounding.accepted.compactMap { grounded -> ShapedFactCandidate? in
            let key = Self.identity(grounded.subject, grounded.predicate, grounded.object, grounded.evidenceQuote)
            guard let value = canonicalByKey[key] else { return nil }
            return ShapedFactCandidate(candidate: FactCandidate(subject: grounded.subject,
                predicate: grounded.predicate, object: grounded.object, evidenceQuote: grounded.evidenceQuote,
                confidence: grounded.confidence, assertionKind: grounded.assertionKind,
                searchAliases: grounded.searchAliases, sourceAttributionProof: grounded.sourceAttributionProof), canonicalValue: value)
        }
        let spans = Dictionary(uniqueKeysWithValues: shapeIDs.map { ($0, request.request.eligibleSourceSpans) })
        let rejectedReasons = parsed.rejected + grounding.rejected.map { String(describing: $0) }
        // Coverage measures finished source/shape work, independently of rejected candidates.
        let outcome: ShapedFactOutcome
        if canonicalCandidates.isEmpty { outcome = rejectedReasons.isEmpty ? .completeEmpty : .rejected }
        else { outcome = .completeWithResults }
        let coverage = FactShapeCoverage(requestedShapeIDs: shapeIDs, coveredSpansByShape: spans,
            unsupportedShapeIDs: [], unattemptedShapeIDs: [], complete: true)
        return ShapedFactResult(response: response, canonicalCandidates: canonicalCandidates, coverage: coverage,
            rejectedReasons: rejectedReasons, outcome: outcome)
    }

    struct Parsed {
        let candidate: FactCandidate
        let canonical: CanonicalFactValue
    }

    struct ParsedBatch { let accepted: [Parsed]; let rejected: [String]; let missing: Set<String> }
}
