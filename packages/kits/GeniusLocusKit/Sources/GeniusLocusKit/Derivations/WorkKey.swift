import Foundation

/// Equivalent qualified providers recognize the same work independently of device/package.
public struct WorkKey: Codable, Sendable, Hashable {
    public let sourceRevision: SourceRevision
    public let taskID: String
    public let semanticRecipeID: String
    public let catalogID: String
    public let targetPolicyRevision: String
    enum CodingKeys: String, CodingKey {
        case sourceRevision, taskID = "taskId", semanticRecipeID = "semanticRecipeId"
        case catalogID = "catalogId", targetPolicyRevision
    }
    public init(sourceRevision: SourceRevision, taskID: String, semanticRecipeID: String,
                catalogID: String, targetPolicyRevision: String) {
        self.sourceRevision = sourceRevision; self.taskID = taskID
        self.semanticRecipeID = semanticRecipeID; self.catalogID = catalogID
        self.targetPolicyRevision = targetPolicyRevision
    }
    public func canonicalData() throws -> Data { try DerivationIdentity.canonicalData(self) }
    public func digest() throws -> String {
        DerivationIdentity.digest(namespace: "moot.work-key.v1", canonicalData: try canonicalData())
    }
}
