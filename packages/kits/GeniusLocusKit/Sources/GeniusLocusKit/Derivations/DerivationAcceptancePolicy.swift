import Foundation

/// Rank is supplied by the local approved profile catalog, never by a producer.
public struct DerivationAcceptancePolicy: Sendable {
    public let taskID: String
    public let semanticRecipeID: String
    public let catalogID: String
    public let targetPolicyRevision: String
    public let qualityRanks: [String: Int]
    /// This device's active fact-extractor recipe (LocusKit's active
    /// `fact_extractor_models` row), or nil when the policy has none. Between
    /// results of equal rank and completeness, the one whose `providerRecipeID`
    /// is this recipe is selected (`DerivationStore.commit`). Local policy: it is
    /// never read from a producer and never synced.
    public let activeProviderRecipeID: String?
    public init(taskID: String, semanticRecipeID: String, catalogID: String,
                targetPolicyRevision: String, qualityRanks: [String: Int],
                activeProviderRecipeID: String? = nil) {
        self.taskID = taskID; self.semanticRecipeID = semanticRecipeID; self.catalogID = catalogID
        self.targetPolicyRevision = targetPolicyRevision; self.qualityRanks = qualityRanks
        self.activeProviderRecipeID = activeProviderRecipeID
    }
    /// This policy with `recipeID` as the active recipe (nil removes it).
    public func withActiveProviderRecipe(_ recipeID: String?) -> DerivationAcceptancePolicy {
        .init(taskID: taskID, semanticRecipeID: semanticRecipeID, catalogID: catalogID,
              targetPolicyRevision: targetPolicyRevision, qualityRanks: qualityRanks,
              activeProviderRecipeID: recipeID)
    }
}
