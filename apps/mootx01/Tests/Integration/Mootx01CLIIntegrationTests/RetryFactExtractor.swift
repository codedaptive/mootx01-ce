// RetryFactExtractor.swift
//
// A stub fact extractor for DrainDutyPassInstantTests. A provisioned estate
// carries fact sources of its own beside the one a test captures, so the stub
// answers by source: the target source's first request is malformed (GLK
// schedules its retry 30 s out) and every later one returns the one fact its
// text grounds; every other source gets no candidates, so it completes empty
// and never retries. A shared answer for all sources would fail grounding on
// the others and leave them retrying too.

#if os(macOS)
import FactExtractionKit

actor RetryFactExtractor: FactExtractor {
    nonisolated let spec = FactExtractorModelSpec(
        providerID: "drain-test", modelID: "retry", modelVersion: "1",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
        maximumInputCharacters: 16_384, maximumFactsPerSource: 8)
    /// The drawer whose first request is answered malformed.
    let targetSourceID: String
    /// The fact the target source's text grounds, returned after its first request.
    static let fact = FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
        evidenceQuote: "Jack's birthday is June 20th.", confidence: 0.97)
    private var targetCalls = 0

    init(targetSourceID: String) {
        self.targetSourceID = targetSourceID
    }

    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        var candidates: [FactCandidate] = []
        if request.sourceID == targetSourceID {
            targetCalls += 1
            if targetCalls == 1 { throw FactExtractionError.malformedResponse("fixture") }
            candidates = [Self.fact]
        }
        return FactExtractionResponse(
            sourceDigest: request.sourceDigest, providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
            candidates: candidates)
    }
}
#endif
