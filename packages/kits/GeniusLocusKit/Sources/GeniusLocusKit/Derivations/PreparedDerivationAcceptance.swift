import Foundation

public struct PreparedDerivationAcceptance: Sendable {
    public let result: DerivationResult
    public let artifacts: [String: Data]
    public let qualityRank: Int
    /// The preparing policy's `activeProviderRecipeID`.
    public let activeProviderRecipeID: String?
    // Prepared values are minted by deterministic validation only.
    init(result: DerivationResult, artifacts: [String: Data], qualityRank: Int, activeProviderRecipeID: String?) {
        self.result = result; self.artifacts = artifacts; self.qualityRank = qualityRank
        self.activeProviderRecipeID = activeProviderRecipeID
    }
}
