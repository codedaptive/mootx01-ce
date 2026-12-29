import Foundation

public struct FactSourceRevision: Codable, Equatable, Hashable, Sendable {
    public let estateID: String
    public let sourceID: String
    public let contentDigest: String
    public let contextRevision: String

    public init(estateID: String, sourceID: String, contentDigest: String, contextRevision: String) {
        self.estateID = estateID
        self.sourceID = sourceID
        self.contentDigest = contentDigest
        self.contextRevision = contextRevision
    }

    private enum CodingKeys: String, CodingKey {
        case estateID = "estateId"
        case sourceID = "sourceId"
        case contentDigest
        case contextRevision
    }
}
