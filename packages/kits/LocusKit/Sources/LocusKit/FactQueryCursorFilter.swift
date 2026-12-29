import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

struct FactQueryCursorFilter: Codable {
    let catalogID: String
    let shapeID: String?
    let predicateIDs: [String]
    let subject: String?
    let textQuery: String?
    let maxFactSensitivity: Int64?
    let exportableFactsOnly: Bool
    let object: String?
    let predicate: String?
    let templateMask: Int64?
    /// Omitted from the encoded filter when nil, so a query without it keeps its digest.
    let reviewState: String?
    /// The event-time window bounds; omitted when nil for the same reason.
    let eventAfterMillis: Int64?
    let eventBeforeMillis: Int64?
    let sourceIDs: [String]?
    let sourceStates: [String]
    let assertionKinds: [String]
    let polarities: [String]
    let modalities: [String]
    let limit: Int
}
