import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension TypedFactProgress {
    mutating func append(result: ShapedFactResult, excludedShapeIDs: [String], qualificationWorkKey: String?,
        request: FactExtractionRequest, chunk: FactSourceChunk, spec: FactExtractorModelSpec, library: FactTemplateLibrary?,
        expectedShapeIDs: [String]) throws {
        var counts = rejectionReasonCounts ?? [:]
        for reason in result.rejectedReasons {
            let code = FactRejectionDiagnostics.code(reason)
            counts[code] = min(1_000_000, min(1_000_000, max(0, counts[code] ?? 0)) + 1)
        }
        rejectionReasonCounts = counts.isEmpty ? nil : counts
        let catalog = Set(FactShapeCatalog.shapes.map(\.id))
        let expected = Set(expectedShapeIDs)
        guard !expected.isEmpty, expected.isSubset(of: catalog), expected.count == expectedShapeIDs.count,
              (coveredRanges.isEmpty && (partialRangesByShape ?? [:]).isEmpty) || Set(coverage.requestedShapeIDs) == expected else {
            throw FactExtractionError.invalidRequest("typed provider shape scope changed or is invalid")
        }
        let partial = result.outcome == .partial
        let requested = Set(result.coverage.requestedShapeIDs)
        let unattempted = Set(result.coverage.unattemptedShapeIDs)
        let extracted = partial ? Set(result.coverage.coveredSpansByShape.keys) : requested
        let excluded = Set(excludedShapeIDs)
        guard [.completeWithResults, .completeEmpty, .partial, .rejected].contains(result.outcome),
              (result.outcome != .completeEmpty || result.rejectedReasons.isEmpty),
              (result.outcome != .rejected || !result.rejectedReasons.isEmpty),
              result.coverage.complete != partial, result.coverage.unsupportedShapeIDs.isEmpty,
              partial || unattempted.isEmpty,
              !partial || (!unattempted.isEmpty && extracted.isDisjoint(with: unattempted)
                  && extracted.union(unattempted) == requested),
              requested.count == result.coverage.requestedShapeIDs.count,
              requested.isDisjoint(with: excluded), requested.union(excluded) == expected,
              excluded.isEmpty || qualificationWorkKey != nil,
              result.canonicalCandidates.map(\.candidate) == result.response.candidates,
              partial || ((result.outcome == .completeEmpty || result.outcome == .rejected) == result.canonicalCandidates.isEmpty) else {
            let counts = Dictionary(grouping: result.rejectedReasons.map { String($0.prefix(96)) }, by: { $0 })
            let reasons = counts.keys.sorted().prefix(8).map { "\($0)=\(counts[$0]?.count ?? 0)" }.joined(separator: ",")
            throw FactExtractionError.invalidRequest("typed extraction has rejected, partial or unsupported work; outcome=\(result.outcome.rawValue); accepted=\(result.canonicalCandidates.count); rejected=\(result.rejectedReasons.count); reasons=[\(reasons)]")
        }
        for id in extracted {
            guard Self.covers(result.coverage.coveredSpansByShape[id] ?? [], chunk: chunk) else {
                throw FactExtractionError.invalidRequest("typed extraction did not cover requested shape")
            }
        }
        let groundedCandidates: [GroundedFactCandidate]
        if result.canonicalCandidates.contains(where: { $0.canonicalValue.templatePayload != nil }) {
            // Distinct complete template fields may have the same legacy triple.
            // Ground each independently; the canonical payload participates in dedup and fact IDs.
            groundedCandidates = try result.canonicalCandidates.map { item in
                let response = FactExtractionResponse(sourceDigest: result.response.sourceDigest,
                    providerID: result.response.providerID, modelID: result.response.modelID,
                    modelVersion: result.response.modelVersion, schemaVersion: result.response.schemaVersion,
                    candidates: [item.candidate])
                let grounded = FactGroundingValidator.validateChunk(response: response, request: request, chunk: chunk, expectedSpec: spec)
                guard grounded.rejected.isEmpty, grounded.accepted.count == 1 else {
                    throw FactExtractionError.invalidRequest("typed extraction failed source grounding")
                }
                return grounded.accepted[0]
            }
        } else {
            let grounded = FactGroundingValidator.validateChunk(response: result.response, request: request, chunk: chunk, expectedSpec: spec)
            guard grounded.rejected.isEmpty, grounded.accepted.count == result.canonicalCandidates.count else {
                throw FactExtractionError.invalidRequest("typed extraction failed source grounding")
            }
            groundedCandidates = grounded.accepted
        }
        var additions: [TypedFactCandidate] = []
        for (candidate, shaped) in zip(groundedCandidates, result.canonicalCandidates) {
            let value = shaped.canonicalValue
            guard requested.contains(value.shapeID),
                  FactDerivationAdapter.validatesCanonical(candidate: shaped.candidate, value: value, source: chunk.text,
                      library: library) else {
                throw FactExtractionError.invalidRequest("typed canonical normalization rejected a candidate")
            }
            let key = GeniusLocusKit.factSemanticKey(candidate, digest: request.sourceDigest, spec: spec)
            if !candidates.contains(where: { GeniusLocusKit.factSemanticKey($0.candidate,
                digest: request.sourceDigest, spec: spec) == key && $0.canonicalValue == value }) {
                additions.append(.init(candidate: candidate, canonicalValue: value, judgeSource: shaped.judgeSource))
            }
        }
        coveredShapeIds = expected == catalog ? nil : expected.sorted()
        candidates.append(contentsOf: additions)
        let range = SourceByteRange(start: chunk.span.startUTF8Byte, end: chunk.span.endUTF8Byte)
        if partial {
            var ranges = partialRangesByShape ?? [:]
            for shape in extracted where !(ranges[shape] ?? []).contains(range) { ranges[shape, default: []].append(range) }
            partialRangesByShape = ranges
        } else { coveredRanges.append(range) }
        if !excluded.isEmpty, let qualificationWorkKey {
            var ranges = partialRangesByShape ?? [:]
            for shape in excluded where !(ranges[shape] ?? []).contains(range) { ranges[shape, default: []].append(range) }
            partialRangesByShape = ranges
            var scopes = qualifiedExclusionRanges ?? [:]
            if !(scopes[qualificationWorkKey] ?? []).contains(range) { scopes[qualificationWorkKey, default: []].append(range) }
            qualifiedExclusionRanges = scopes
            qualifiedExcludedShapes[qualificationWorkKey] = Array(Set(qualifiedExcludedShapes[qualificationWorkKey] ?? []).union(excluded)).sorted()
        }
    }
    private static func covers(_ spans: [FactSourceSpan], chunk: FactSourceChunk) -> Bool {
        let scalars = Array(chunk.text.unicodeScalars)
        var intervals: [(Int, Int)] = []
        for span in spans {
            let start = span.start - chunk.span.start, end = span.end - chunk.span.start
            guard start >= 0, end >= start, end <= scalars.count else { return false }
            let startByte = chunk.span.startUTF8Byte + String(String.UnicodeScalarView(scalars[..<start])).utf8.count
            let endByte = chunk.span.startUTF8Byte + String(String.UnicodeScalarView(scalars[..<end])).utf8.count
            guard startByte == span.startUTF8Byte, endByte == span.endUTF8Byte else { return false }
            intervals.append((startByte, endByte))
        }
        var through = chunk.span.startUTF8Byte
        for (start, end) in intervals.sorted(by: { $0.0 < $1.0 }) {
            guard start <= through else { return false }; through = max(through, end)
        }
        return through == chunk.span.endUTF8Byte
    }
}
