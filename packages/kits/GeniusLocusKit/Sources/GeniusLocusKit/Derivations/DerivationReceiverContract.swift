import Foundation

/// A contract approved locally together with the package/recipe catalog.
/// Facts use the fact-extraction contracts automatically. Classifier policy
/// revisions and filing thresholds must be explicit local configuration.
public struct DerivationReceiverContract: Codable, Sendable {
    public let taskID: String
    public let semanticRecipeID: String
    public let catalogID: String
    public let targetPolicyRevision: String
    public let qualityProfileID: String
    public let minimumScore: Double?
    public let latticeDepth: Int?
    public init(taskID: String, semanticRecipeID: String, catalogID: String,
                targetPolicyRevision: String, qualityProfileID: String,
                minimumScore: Double? = nil, latticeDepth: Int? = nil) {
        self.taskID = taskID; self.semanticRecipeID = semanticRecipeID; self.catalogID = catalogID
        self.targetPolicyRevision = targetPolicyRevision; self.qualityProfileID = qualityProfileID
        self.minimumScore = minimumScore; self.latticeDepth = latticeDepth
    }
    enum CodingKeys: String, CodingKey {
        case taskID = "taskId", semanticRecipeID = "semanticRecipeId", catalogID = "catalogId"
        case targetPolicyRevision, qualityProfileID = "qualityProfileId", minimumScore, latticeDepth
    }
}
