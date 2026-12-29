import Foundation

/// Locally accepted catalog entries, never copied from advertisements.
public struct QualifiedWorkerProfile: Codable, Sendable, Equatable {
    enum CodingKeys: String, CodingKey {
        case taskID = "taskId"
        case language
        case shapeIDs = "shapeIds"
        case packageID = "packageId"
        case providerRecipeID = "providerRecipeId"
        case contractVersion
        case qualityProfileID = "qualityProfileId"
        case rank
    }

    public let taskID: String
    public let language: String
    public let shapeIDs: Set<String>
    public let packageID: String
    public let providerRecipeID: String
    public let contractVersion: Int
    public let qualityProfileID: String
    public let rank: Int
    public init(taskID: String, language: String, shapeIDs: Set<String>, packageID: String,
                providerRecipeID: String, contractVersion: Int, qualityProfileID: String, rank: Int) {
        self.taskID = taskID; self.language = language; self.shapeIDs = shapeIDs
        self.packageID = packageID; self.providerRecipeID = providerRecipeID
        self.contractVersion = contractVersion; self.qualityProfileID = qualityProfileID; self.rank = rank
    }
    func approves(_ r: ProviderRegistration, language: String, shapes: Set<String>) -> Bool {
        taskID == r.taskID && self.language == language && shapes.isSubset(of: shapeIDs)
        && packageID == r.packageID && providerRecipeID == r.providerRecipeID
        && contractVersion == r.contractVersion && qualityProfileID == r.qualityProfileID
    }
}
