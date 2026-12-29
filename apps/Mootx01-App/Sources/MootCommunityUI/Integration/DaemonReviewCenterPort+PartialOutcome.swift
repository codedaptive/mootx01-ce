import Foundation
import MootCommunityGateway
import ServingLib

extension DaemonReviewCenterPort {
    /// Decodes a `partiallyApplied` action reply; nil when it is malformed.
    static func partialOutcome(_ object: [String: JSONValue]) -> ReviewActionOutcome? {
        // S-634: the contract types each kept id as a non-empty string, so a non-string or empty id
        // makes the reply malformed. An empty array is valid: the daemon sends [] when only skipped
        // records made the outcome partial.
        guard let keptValues = object["keptMemoryIDs"]?.arrayValue,
              let skippedRaw = object["skippedCount"]?.integerValue,
              let skippedCount = Int(exactly: skippedRaw), skippedCount >= 0 else { return nil }
        let kept = keptValues.compactMap(\.stringValue).filter { !$0.isEmpty }
        guard kept.count == keptValues.count else { return nil }
        return .partiallyApplied(keptMemoryIDs: kept, skippedCount: skippedCount)
    }
}
