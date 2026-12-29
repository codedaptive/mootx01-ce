import Foundation

public struct DerivationResultPart: Codable, Sendable, Equatable {
    public let resultID: String
    public let artifactID: String
    public let partIndex: Int
    public let digest: String
    public let bytes: Data
    enum CodingKeys: String, CodingKey {
        case resultID = "resultId", artifactID = "artifactId", partIndex, digest, bytes
    }
    public init(resultID: String, artifactID: String, partIndex: Int, bytes: Data) {
        self.resultID = resultID; self.artifactID = artifactID; self.partIndex = partIndex
        self.digest = DerivationIdentity.rawDigest(bytes); self.bytes = bytes
    }
}
