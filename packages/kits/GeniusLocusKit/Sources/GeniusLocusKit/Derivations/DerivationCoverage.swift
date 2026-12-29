import Foundation

/// Part of a received type (the envelope): `coveredRangesByShape` is a
/// dictionary position, and a field added here is classified in `ReceivedJSON`
/// (`dictionaryPositions`, `identifierPositions`, `integerPositions`,
/// `textPositions`, `numberPositions`).
public struct DerivationCoverage: Codable, Sendable, Equatable {
    public let requestedShapeIDs: [String]
    public let coveredRangesByShape: [String: [SourceByteRange]]
    public let omittedRanges: [SourceByteRange]
    public let complete: Bool
    public let reason: String?
    enum CodingKeys: String, CodingKey {
        case requestedShapeIDs = "requestedShapeIds", coveredRangesByShape, omittedRanges, complete, reason
    }
    public init(requestedShapeIDs: [String], coveredRangesByShape: [String: [SourceByteRange]],
                omittedRanges: [SourceByteRange] = [], complete: Bool, reason: String? = nil) {
        self.requestedShapeIDs = requestedShapeIDs; self.coveredRangesByShape = coveredRangesByShape
        self.omittedRanges = omittedRanges; self.complete = complete; self.reason = reason
    }
    public func validates(sourceUTF8ByteCount: Int, outcome: DerivationOutcome) -> Bool {
        guard sourceUTF8ByteCount >= 0, !requestedShapeIDs.isEmpty,
              requestedShapeIDs.allSatisfy({ !$0.isEmpty }),
              Set(coveredRangesByShape.keys).isSubset(of: Set(requestedShapeIDs)) else { return false }
        let allRanges = coveredRangesByShape.values.flatMap { $0 } + omittedRanges
        guard allRanges.allSatisfy({ $0.start >= 0 && $0.end >= $0.start && $0.end <= sourceUTF8ByteCount }) else { return false }
        let successful = outcome == .completeWithResults || outcome == .completeEmpty || outcome == .filteredNegative
        guard complete == successful else { return false }
        if !complete { return true }
        guard omittedRanges.isEmpty else { return false }
        return Set(requestedShapeIDs).allSatisfy { shape in
            let ranges = Self.union(coveredRangesByShape[shape] ?? [])
            return ranges == [SourceByteRange(start: 0, end: sourceUTF8ByteCount)]
        }
    }

    /// Invalid intervals remain invalid: normalization must never repair a
    /// producer's negative or reversed offsets into successful coverage.
    var normalized: Self {
        Self(requestedShapeIDs: Array(Set(requestedShapeIDs)).sorted(),
             coveredRangesByShape: coveredRangesByShape.mapValues(Self.union),
             omittedRanges: Self.union(omittedRanges), complete: complete, reason: reason)
    }

    private static func union(_ ranges: [SourceByteRange]) -> [SourceByteRange] {
        let sorted = ranges.sorted { $0.start == $1.start ? $0.end < $1.end : $0.start < $1.start }
        guard sorted.allSatisfy({ $0.start >= 0 && $0.end >= $0.start }) else { return sorted }
        var merged: [SourceByteRange] = []
        for range in sorted {
            if let last = merged.last, range.start <= last.end {
                merged[merged.count - 1] = SourceByteRange(start: last.start, end: max(last.end, range.end))
            } else { merged.append(range) }
        }
        return merged
    }
}
