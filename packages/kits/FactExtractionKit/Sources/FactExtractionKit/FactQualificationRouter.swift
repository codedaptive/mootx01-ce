import Foundation

/// Qualification can narrow extraction only for a measured filter profile.
/// Every uncertain result preserves the complete requested extraction scope.
public enum FactQualificationRouter {
    public static func plan(request: FactQualificationRequest,
                            result: Result<FactQualificationResult, FactExtractionError>,
                            policy: FactQualificationPolicy) -> FactQualificationPlan {
        func fallback(_ disposition: FactQualificationDisposition, _ complete: Bool = false,
                      _ value: FactQualificationResult? = nil, _ reason: String? = nil) -> FactQualificationPlan {
            .init(disposition: disposition, extractionRequest: request.source,
                  coverageComplete: complete, qualificationResult: value,
                  policyProfileID: policy.profileID, reason: reason)
        }
        let value: FactQualificationResult
        switch result {
        case .success(let success): value = success
        case .failure: return fallback(policy.mode == .shadow ? .shadow : .abstained,
                                       false, nil, "provider_error")
        }
        guard value.inputIdentity == request.inputIdentity,
              value.packageID == request.packageID,
              value.providerRecipeID == request.providerRecipeID,
              value.catalogID == request.source.catalogID,
              value.catalogVersion == request.catalogVersion,
              value.catalogDigest == request.catalogDigest else {
            return fallback(policy.mode == .shadow || !policy.qualifiedForFiltering ? .shadow : .unsupported, false, value,
                            "identity_mismatch")
        }
        let coverage = !value.truncated && covers(value.coveredSpans,
                                                   request.source.request.eligibleSourceSpans,
                                                   in: request.source.request.sourceText)
        if policy.mode == .shadow || !policy.qualifiedForFiltering {
            return fallback(.shadow, coverage, value)
        }
        guard let language = request.source.languageHint?.lowercased(),
              policy.languages.map({ $0.lowercased() }).contains(language) else {
            return fallback(.unsupported, false, value, "unsupported_language")
        }
        guard request.source.catalogID == FactShapeCatalog.catalogID,
              request.catalogVersion == FactShapeCatalog.version,
              request.catalogDigest == FactShapeCatalog.digest,
              policy.negativeThreshold >= 0,
              policy.positiveThreshold <= 1,
              policy.negativeThreshold < policy.positiveThreshold else {
            return fallback(.unsupported, false, value, "unqualified_catalog_or_policy")
        }
        guard coverage else { return fallback(.partial, false, value, "partial_coverage") }
        let labels = request.labels
        let allowed = Set(labels.map(\.id))
        guard value.scores.allSatisfy({ allowed.contains($0.shapeID) }),
              Set(value.scores.map(\.shapeID)).count == value.scores.count else {
            return fallback(.unsupported, false, value, "unknown_or_duplicate_label")
        }
        guard labels.count == request.source.shapeIDs.count,
              Set(labels.map(\.id)).count == labels.count,
              value.scores.count == labels.count,
              Set(value.scores.map(\.shapeID)) == Set(labels.map(\.id)),
              value.scores.allSatisfy({ $0.score.isFinite && (0...1).contains($0.score) }) else {
            return fallback(.partial, false, value, "partial_labels")
        }
        let byID = Dictionary(uniqueKeysWithValues: value.scores.map { ($0.shapeID, $0.score) })
        guard !labels.contains(where: { label in
            guard let score = byID[label.id] else { return true }
            return score > policy.negativeThreshold && score < policy.positiveThreshold
        }) else { return fallback(.abstained, true, value, "ambiguous_scores") }
        let positive = labels.compactMap { label -> String? in
            guard let score = byID[label.id] else { return nil }
            return score >= policy.positiveThreshold ? label.id : nil
        }
        if positive.isEmpty {
            return .init(disposition: .negative, extractionRequest: nil,
                         coverageComplete: true, qualificationResult: value,
                         policyProfileID: policy.profileID, reason: "filtered_negative")
        }
        let shaped = ShapedFactRequest(request: request.source.request,
            sourceRevision: request.source.sourceRevision, catalogID: request.source.catalogID,
            shapeIDs: positive, languageHint: request.source.languageHint,
            attribution: request.source.attribution, sourceContext: request.source.sourceContext,
            workBudget: request.source.workBudget, sourceAccess: request.source.sourceAccess)
        return .init(disposition: .positive, extractionRequest: shaped,
                     coverageComplete: true, qualificationResult: value,
                     policyProfileID: policy.profileID, reason: nil)
    }

    private static func covers(_ covered: [FactSourceSpan], _ required: [FactSourceSpan],
                               in text: String) -> Bool {
        guard !required.isEmpty else { return false }
        let baseScalar = required.map(\.start).min()!
        let baseByte = required.map(\.startUTF8Byte).min()!
        var offsets = [0]
        for scalar in text.unicodeScalars { offsets.append(offsets.last! + String(scalar).utf8.count) }
        func valid(_ span: FactSourceSpan) -> Bool {
            span.start >= baseScalar && span.end > span.start && span.end - baseScalar < offsets.count &&
            span.startUTF8Byte == baseByte + offsets[span.start - baseScalar] &&
            span.endUTF8Byte == baseByte + offsets[span.end - baseScalar]
        }
        guard covered.allSatisfy(valid), required.allSatisfy(valid) else { return false }
        func coversAxis(_ start: Int, _ end: Int, _ intervals: [(Int, Int)]) -> Bool {
            var cursor = start
            for (lower, upper) in intervals.sorted(by: { $0.0 < $1.0 }) where upper > cursor {
                if lower > cursor { break }
                cursor = max(cursor, upper)
                if cursor >= end { return true }
            }
            return cursor >= end
        }
        for span in required {
            guard coversAxis(span.start, span.end, covered.map { ($0.start, $0.end) }),
                  coversAxis(span.startUTF8Byte, span.endUTF8Byte,
                             covered.map { ($0.startUTF8Byte, $0.endUTF8Byte) }) else { return false }
        }
        return true
    }
}
