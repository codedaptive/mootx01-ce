import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension FactQualificationDerivation {
    /// The coverage of a chunk qualification for `shapes` over `scope`: each
    /// shape covered by exactly the scope, the omitted ranges exactly the
    /// source outside it, complete, reason `qualification-scope-v1:<start>:<end>`
    /// (what `DerivationCoverage.qualificationScope` reads back). Throws when
    /// the scope or shapes would not read back as a chunk qualification.
    static func scopedReceiptCoverage(shapes: [String], scope: SourceByteRange,
                                      sourceUTF8ByteCount end: Int) throws -> DerivationCoverage {
        let sorted = Array(Set(shapes)).sorted()
        var omitted: [SourceByteRange] = []
        if scope.start > 0 { omitted.append(SourceByteRange(start: 0, end: scope.start)) }
        if scope.end < end { omitted.append(SourceByteRange(start: scope.end, end: end)) }
        let coverage = DerivationCoverage(requestedShapeIDs: sorted,
            coveredRangesByShape: Dictionary(uniqueKeysWithValues: sorted.map { ($0, [scope]) }),
            omittedRanges: omitted, complete: true,
            reason: "qualification-scope-v1:\(scope.start):\(scope.end)")
        guard !sorted.isEmpty, coverage.qualificationScope(sourceUTF8ByteCount: end) == scope else {
            throw DerivationStoreError.invalid("invalid exclusion scope")
        }
        return coverage
    }
}
