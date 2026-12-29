import Foundation

public struct FactQualificationResult: Codable, Equatable, Sendable {
    public let inputIdentity: String
    public let packageID: String
    public let providerRecipeID: String
    public let catalogID: String
    public let catalogVersion: Int
    public let catalogDigest: String
    public let scores: [FactQualificationScore]
    public let coveredSpans: [FactSourceSpan]
    public let truncated: Bool

    public init(inputIdentity: String, packageID: String, providerRecipeID: String,
                catalogID: String, catalogVersion: Int, catalogDigest: String,
                scores: [FactQualificationScore], coveredSpans: [FactSourceSpan],
                truncated: Bool) {
        self.inputIdentity = inputIdentity; self.packageID = packageID
        self.providerRecipeID = providerRecipeID; self.catalogID = catalogID
        self.catalogVersion = catalogVersion; self.catalogDigest = catalogDigest
        self.scores = scores; self.coveredSpans = coveredSpans; self.truncated = truncated
    }
}
