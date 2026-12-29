import Foundation

/// Source identity excludes current visibility and supersession state.
public struct SourceRevision: Codable, Sendable, Hashable {
    public let estateID: String
    public let sourceID: String
    public let contentDigest: String
    public let contextRevision: String
    enum CodingKeys: String, CodingKey {
        case estateID = "estateId", sourceID = "sourceId", contentDigest, contextRevision
    }
    public init(estateID: String, sourceID: String, contentDigest: String, contextRevision: String) {
        self.estateID = estateID; self.sourceID = sourceID
        self.contentDigest = contentDigest; self.contextRevision = contextRevision
    }
    public func canonicalData() throws -> Data { try DerivationIdentity.canonicalData(self) }
    public func digest() throws -> String {
        DerivationIdentity.digest(namespace: "moot.source-revision.v1", canonicalData: try canonicalData())
    }
}
