import FactExtractionKit
import Foundation

/// The chunk-scoped qualification receipts a fact result may cite. Chunk
/// qualifications are written by `FactQualificationDerivation.publishExclusions`;
/// template selections are read here so a citing fact result can be checked.
extension DerivationCoverage {
    /// A completed negative decision for a declared subset of shapes in one
    /// source chunk (reason `qualification-scope-v1:<start>:<end>`), or nil.
    /// It is not whole-source completion: every requested shape is covered by
    /// exactly the scope, and the omitted ranges are exactly the rest.
    func qualificationScope(sourceUTF8ByteCount: Int) -> SourceByteRange? {
        // Canonical numbers only, as the exclusion grammar reads them, so one
        // chunk decision has one byte form.
        guard let reason, let body = ReceivedText.stripPrefix(reason, "qualification-scope-v1:"),
              let (startText, endText) = ReceivedText.splitOnce(body, on: ":"),
              let start = ExclusionReason.uint(startText), let end = ExclusionReason.uint(endText) else { return nil }
        let scope = SourceByteRange(start: start, end: end)
        guard complete, scope.start >= 0, scope.end > scope.start, scope.end <= sourceUTF8ByteCount else { return nil }
        let shapes = Set(requestedShapeIDs)
        let catalog = Set(FactShapeCatalog.shapes.map(\.id))
        guard !shapes.isEmpty, shapes.count == requestedShapeIDs.count, shapes.isSubset(of: catalog),
              coveredRangesByShape.count == shapes.count,
              shapes.allSatisfy({ coveredRangesByShape[$0] == [scope] }) else { return nil }
        var omitted: [SourceByteRange] = []
        if scope.start > 0 { omitted.append(SourceByteRange(start: 0, end: scope.start)) }
        if scope.end < sourceUTF8ByteCount { omitted.append(SourceByteRange(start: scope.end, end: sourceUTF8ByteCount)) }
        return omittedRanges == omitted ? scope : nil
    }

    /// The chunk work policy derived from a trusted base classifier policy:
    /// receivers configure the base once, never one policy per chunk.
    func scopedQualificationPolicyRevision(basePolicy: String) -> String? {
        guard let sourceBytes = (coveredRangesByShape.values.flatMap { $0 } + omittedRanges).map(\.end).max(),
              let scope = qualificationScope(sourceUTF8ByteCount: sourceBytes) else { return nil }
        return DerivationIdentity.contentDigest(basePolicy + "|qualification-scope-v1|\(scope.start):\(scope.end)|"
            + requestedShapeIDs.sorted().joined(separator: ","))
    }

    /// A bounded routing decision, including an empty template selection
    /// (reason `template-selection-v1:` followed by a received
    /// `[catalog, templateIDs, scope]` body), or nil. It never asserts that
    /// any canonical fact shape is absent.
    func templateSelectionScope(sourceUTF8ByteCount: Int) -> SourceByteRange? {
        guard let reason, let body = ReceivedText.stripPrefix(reason, "template-selection-v1:"),
              let selection = try? ReceivedJSON.decode(ReceivedTemplateSelection.self, from: Data(body.utf8)),
              !selection.catalogID.isEmpty, selection.templateIDs.allSatisfy({ !$0.isEmpty }),
              // Strictly ascending by UTF-8 bytes, not Unicode collation.
              zip(selection.templateIDs, selection.templateIDs.dropFirst())
                .allSatisfy({ Array($0.utf8).lexicographicallyPrecedes(Array($1.utf8)) }) else { return nil }
        let bounded = DerivationCoverage(requestedShapeIDs: requestedShapeIDs, coveredRangesByShape: coveredRangesByShape,
            omittedRanges: omittedRanges, complete: complete,
            reason: "qualification-scope-v1:\(selection.scope.start):\(selection.scope.end)")
        return bounded.qualificationScope(sourceUTF8ByteCount: sourceUTF8ByteCount)
    }

    /// The selection work policy derived from a trusted base classifier
    /// policy and the selection's own reason.
    func templateSelectionPolicyRevision(basePolicy: String) -> String? {
        guard let sourceBytes = (coveredRangesByShape.values.flatMap { $0 } + omittedRanges).map(\.end).max(),
              templateSelectionScope(sourceUTF8ByteCount: sourceBytes) != nil, let reason else { return nil }
        return DerivationIdentity.contentDigest(basePolicy + "|" + reason)
    }
}
