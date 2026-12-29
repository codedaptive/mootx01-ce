import Foundation

/// Explicit consent binds exact source/task revisions, never a moving corpus query.
public struct ProviderUpgradePolicy: Codable, Sendable, Equatable {
    public enum Mode: String, Codable, Sendable { case disabled, selectedSources }
    public let mode: Mode
    public let workKeys: [WorkKey]
    public let maximumSourcesPerBatch: Int
    public init(mode: Mode = .disabled, workKeys: [WorkKey] = [], maximumSourcesPerBatch: Int = 1) {
        self.mode = mode; self.workKeys = workKeys; self.maximumSourcesPerBatch = maximumSourcesPerBatch
    }
    public func validate(taskID: String, estateID: String) throws {
        guard (1...32).contains(maximumSourcesPerBatch), workKeys.count <= 128,
              Set(workKeys).count == workKeys.count,
              mode == .disabled || !workKeys.isEmpty,
              workKeys.allSatisfy({ $0.taskID == taskID && $0.sourceRevision.estateID == estateID
                && !$0.sourceRevision.sourceID.isEmpty && !$0.sourceRevision.contentDigest.isEmpty
                && !$0.semanticRecipeID.isEmpty && !$0.catalogID.isEmpty && !$0.targetPolicyRevision.isEmpty }) else {
            throw DerivationStoreError.invalid("invalid bounded provider upgrade policy")
        }
    }
}
