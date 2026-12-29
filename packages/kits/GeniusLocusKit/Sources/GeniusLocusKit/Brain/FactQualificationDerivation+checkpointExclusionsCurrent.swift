import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension FactQualificationDerivation {
    /// Whether every exclusion a typed checkpoint holds still cites a chunk
    /// qualification accepted here as a negative under the current
    /// whole-source key `base`: each key has exactly one recorded range, is
    /// the digest of `scopedWorkKey(base, shapes, range)`, and its accepted
    /// receipt is `filteredNegative`. A key with no recorded range is not
    /// current.
    static func checkpointExclusionsCurrent(base: WorkKey, typed: TypedFactProgress,
                                            derivations: DerivationStore) async throws -> Bool {
        for (digest, shapes) in typed.qualifiedExcludedShapes {
            guard let ranges = typed.qualifiedExclusionRanges?[digest], ranges.count == 1 else { return false }
            let work = scopedWorkKey(base, shapes: shapes, scope: ranges[0])
            guard try work.digest() == digest,
                  try await derivations.accepted(workKey: work)?.outcome == .filteredNegative else { return false }
        }
        return true
    }
}
