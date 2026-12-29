import Foundation
import CryptoKit
import PersistenceKit

/// Full SourceRevision is GLK-owned; this lower-level binding retains its digest.
public struct FactDerivationBinding: Codable, Sendable, Equatable {
    public let factID: String
    public let resultID: String
    public let sourceRevisionDigest: String
    public let workKeyDigest: String
    enum CodingKeys: String, CodingKey {
        case factID = "factId", resultID = "resultId", sourceRevisionDigest, workKeyDigest
    }
    public init(factID: String, resultID: String, sourceRevisionDigest: String, workKeyDigest: String) {
        self.factID = factID; self.resultID = resultID; self.sourceRevisionDigest = sourceRevisionDigest
        self.workKeyDigest = workKeyDigest
    }
}
