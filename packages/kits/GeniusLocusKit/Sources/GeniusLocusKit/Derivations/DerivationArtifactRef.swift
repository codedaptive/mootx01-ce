import Foundation

public struct DerivationArtifactRef: Codable, Sendable, Equatable {
    public let artifactID: String
    public let kind: String
    public let contractVersion: Int
    public let digest: String
    public let byteCount: Int
    public let partCount: Int
    enum CodingKeys: String, CodingKey {
        case artifactID = "artifactId", kind, contractVersion, digest, byteCount, partCount
    }
    public init(artifactID: String, kind: String, contractVersion: Int = 1, digest: String,
                byteCount: Int, partCount: Int = 1) {
        self.artifactID = artifactID; self.kind = kind; self.contractVersion = contractVersion
        self.digest = digest; self.byteCount = byteCount; self.partCount = partCount
    }
}
