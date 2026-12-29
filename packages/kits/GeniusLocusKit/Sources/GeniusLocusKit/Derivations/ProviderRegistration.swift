import Foundation
import PersistenceKit
import SubstrateTypes

/// Registration is metadata only. A lazy-ready package remains eligible without
/// loading its weights. The rank is supplied separately by a local qualification
/// catalog and is never read from this record.
public struct ProviderRegistration: Codable, Sendable, Equatable {
    enum CodingKeys: String, CodingKey {
        case id
        case deviceID = "deviceId"
        case taskID = "taskId"
        case packageID = "packageId"
        case providerRecipeID = "providerRecipeId"
        case contractVersion
        case qualityProfileID = "qualityProfileId"
        case languageSet
        case shapeIDs = "shapeIds"
        case authorizedScopeRef
        case resourceClass
        case readiness
        case issuedAt
        case expiresAt
        case recordRevision
    }

    public let id: String
    public let deviceID: String
    public let taskID: String
    public let packageID: String
    public let providerRecipeID: String
    public let contractVersion: Int
    public let qualityProfileID: String
    public let languageSet: [String]
    public let shapeIDs: [String]
    public let authorizedScopeRef: String
    public let resourceClass: WorkerResourceClass
    public let readiness: WorkerReadiness
    public let issuedAt: Int64
    public let expiresAt: Int64
    public let recordRevision: HLC

    public init(id: String, deviceID: String, taskID: String, packageID: String,
                providerRecipeID: String, contractVersion: Int, qualityProfileID: String,
                languageSet: [String], shapeIDs: [String], authorizedScopeRef: String,
                resourceClass: WorkerResourceClass, readiness: WorkerReadiness,
                issuedAt: Int64, expiresAt: Int64, recordRevision: HLC) {
        self.id = id; self.deviceID = deviceID; self.taskID = taskID
        self.packageID = packageID; self.providerRecipeID = providerRecipeID
        self.contractVersion = contractVersion; self.qualityProfileID = qualityProfileID
        self.languageSet = languageSet; self.shapeIDs = shapeIDs
        self.authorizedScopeRef = authorizedScopeRef; self.resourceClass = resourceClass
        self.readiness = readiness; self.issuedAt = issuedAt; self.expiresAt = expiresAt
        self.recordRevision = recordRevision
    }
}
