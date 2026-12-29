import FactExtractionKit
import Foundation
import LocusKit

struct TypedFactArtifact: Codable, Sendable {
    let facts: [KGFact]
    let canonicalValues: [String: CanonicalFactValue]
    var rejectionReasonCounts: [String: Int]? = nil
}
