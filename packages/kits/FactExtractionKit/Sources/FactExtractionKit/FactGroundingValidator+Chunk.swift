import Foundation

public extension FactGroundingValidator {
    /// Ground only within a source-exact chunk produced by FactSourceChunker.
    /// Preserve original-body offsets without allocating a scalar copy of the
    /// entire memory for every chunk. The caller owns the original snapshot.
    static func validateChunk(
        response: FactExtractionResponse, request: FactExtractionRequest,
        chunk: FactSourceChunk, expectedSpec: FactExtractorModelSpec
    ) -> FactGroundingReport {
        let scalarCount = chunk.text.unicodeScalars.count
        guard request.sourceText == chunk.text, request.eligibleSourceSpans.contains(chunk.span),
              chunk.span.end - chunk.span.start == scalarCount,
              chunk.span.endUTF8Byte - chunk.span.startUTF8Byte == chunk.text.utf8.count else {
            return FactGroundingReport(accepted: [], rejected: [.evidenceOutsideSelectedSpans])
        }
        let local = FactExtractionRequest(sourceID: request.sourceID, sourceDigest: request.sourceDigest,
            sourceText: chunk.text, eligibleSourceSpans: [FactSourceSpan(start: 0, end: scalarCount,
                startUTF8Byte: 0, endUTF8Byte: chunk.text.utf8.count)], maximumFacts: request.maximumFacts)
        let result = validate(response: response, request: local, originalSource: chunk.text, expectedSpec: expectedSpec, sourceSpan: chunk.span)
        return FactGroundingReport(accepted: result.accepted.map { fact in
            GroundedFactCandidate(subject: fact.subject, predicate: fact.predicate, object: fact.object,
                evidenceQuote: fact.evidenceQuote, evidenceSpan: FactSourceSpan(
                    start: chunk.span.start + fact.evidenceSpan.start,
                    end: chunk.span.start + fact.evidenceSpan.end,
                    startUTF8Byte: chunk.span.startUTF8Byte + fact.evidenceSpan.startUTF8Byte,
                    endUTF8Byte: chunk.span.startUTF8Byte + fact.evidenceSpan.endUTF8Byte),
                confidence: fact.confidence, assertionKind: fact.assertionKind,
                searchAliases: fact.searchAliases, searchProjection: fact.searchProjection,
                sourceAttributionProof: fact.sourceAttributionProof)
        }, rejected: result.rejected)
    }
}
