import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

struct TypedFactProgress: Codable, Sendable {
    // Wire key is coveredShapeIds; absent retains legacy full-catalog scope.
    var coveredShapeIds: [String]? = nil
    var candidates: [TypedFactCandidate] = []
    var coveredRanges: [SourceByteRange] = []
    var partialRangesByShape: [String: [SourceByteRange]]? = nil
    var qualifiedExcludedShapes: [String: [String]] = [:]
    /// The chunk byte range each `qualifiedExcludedShapes` key was qualified
    /// over (the scope of the chunk qualification it names). Absent in a
    /// checkpoint written before ranges were recorded.
    var qualifiedExclusionRanges: [String: [SourceByteRange]]? = nil
    var rejectionReasonCounts: [String: Int]? = nil
    var coverage: DerivationCoverage {
        // The exclusion grammar (`ExclusionReason`). A key with recorded
        // ranges cites a chunk qualification (a scoped clause). A key with none
        // comes from a checkpoint written before ranges were recorded, when
        // every exclusion cited a whole-source qualification, so it is written
        // as a whole clause (an empty scope would not parse).
        let reason = qualifiedExcludedShapes.isEmpty ? nil : ExclusionReason.formatExclusions(
            qualifiedExcludedShapes.keys.sorted().map { key in
                let ranges = qualifiedExclusionRanges?[key]
                return ExclusionReason.Clause(digest: key, scope: ranges?.isEmpty == false ? ranges : nil,
                    shapes: (qualifiedExcludedShapes[key] ?? []).sorted())
            })
        let shapes = coveredShapeIds ?? FactShapeCatalog.shapes.map(\.id)
        return DerivationCoverage(requestedShapeIDs: shapes,
            coveredRangesByShape: Dictionary(uniqueKeysWithValues: shapes.map { ($0, coveredRanges + (partialRangesByShape?[$0] ?? [])) }),
            complete: true, reason: reason)
    }
}
