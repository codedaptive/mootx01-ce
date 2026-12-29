import FactExtractionKit
import Foundation

enum NuExtractFactCodec {
    private static let template = """
    {
      "facts": [{
        "subject": "",
        "predicate": "",
        "object": "",
        "evidence": ""
      }]
    }
    """

    static func prompt(for request: FactExtractionRequest) -> String {
        """
        <|input|>
        ### Template:
        \(template)
        ### Text:
        \(request.sourceText)

        <|output|>
        """
    }

    /// A valid explicit empty batch is different from unusable model output.
    static func response(
        from rawOutput: String,
        request: FactExtractionRequest,
        spec: FactExtractorModelSpec
    ) throws -> FactExtractionResponse {
        let rawFacts: [RawFact]
        if let object = firstJSONObject(in: rawOutput),
           let data = object.data(using: .utf8),
           let batch = try? JSONDecoder().decode(RawBatch.self, from: data) {
            guard batch.facts != nil || batch.fact != nil else {
                throw FactExtractionError.malformedResponse("missing fact collection")
            }
            rawFacts = batch.facts ?? batch.fact.map { [$0] } ?? []
        } else {
            throw FactExtractionError.malformedResponse("invalid or incomplete extraction JSON")
        }
        // NuExtract represents absence with an empty template as well as [].
        let candidates = rawFacts.filter { !$0.isExplicitEmpty }.map {
            $0.candidate(sourceText: request.sourceText)
        }
        return FactExtractionResponse(
            sourceDigest: request.sourceDigest,
            providerID: spec.providerID,
            modelID: spec.modelID,
            modelVersion: spec.modelVersion,
            schemaVersion: spec.schemaVersion,
            candidates: candidates)
    }

    private struct RawBatch: Decodable {
        let facts: [RawFact]?
        let fact: RawFact?
    }

    private struct RawFact: Decodable {
        let subject: String?
        let predicate: String?
        let object: String?
        let evidenceQuote: String?

        var isExplicitEmpty: Bool {
            subject == "" && predicate == "" && object == "" && evidenceQuote == ""
        }

        private enum CodingKeys: String, CodingKey {
            case subject, predicate, object
            case evidenceQuote = "evidence"
        }
        /// A missing field is passed through empty; the grounding validator
        /// rejects the candidate as `emptyField` and the other candidates in
        /// the same response survive.
        func candidate(sourceText: String) -> FactCandidate {
            let subject = self.subject ?? ""
            let object = self.object ?? ""
            let evidence = evidenceQuote.flatMap {
                !$0.isEmpty && sourceText.contains($0) ? $0 : nil
            }
                ?? sourceText.split(separator: "\n", omittingEmptySubsequences: true)
                    .map(String.init)
                    .first { line in
                        line.localizedCaseInsensitiveContains(subject)
                            && line.localizedCaseInsensitiveContains(object)
                    }
            return FactCandidate(
                subject: subject,
                predicate: predicate ?? "",
                object: object,
                evidenceQuote: evidence ?? "",
                // Quote grounding is not a calibrated certainty estimate.
                confidence: 0.8,
                assertionKind: .asserted,
                searchAliases: [])
        }
    }
}
