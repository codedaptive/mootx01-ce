import Foundation
import PersistenceKit
import SubstrateTypes

public struct WorkClaim: Codable, Sendable, Equatable {
    enum CodingKeys: String, CodingKey {
        case id
        case sourceID = "sourceId"
        case workKeyDigest
        case deviceID = "deviceId"
        case registrationID = "registrationId"
        case selectionPolicyRevision
        case issuedAt
        case expiresAt
        case recordRevision
    }

    public let id: String
    public let sourceID: String
    public let workKeyDigest: String
    public let deviceID: String
    public let registrationID: String
    public let selectionPolicyRevision: String
    public let issuedAt: Int64
    public let expiresAt: Int64
    public let recordRevision: HLC
    public init(id: String, sourceID: String = "", workKeyDigest: String, deviceID: String, registrationID: String,
                selectionPolicyRevision: String, issuedAt: Int64, expiresAt: Int64, recordRevision: HLC) {
        self.id = id; self.sourceID = sourceID; self.workKeyDigest = workKeyDigest; self.deviceID = deviceID
        self.registrationID = registrationID; self.selectionPolicyRevision = selectionPolicyRevision
        self.issuedAt = issuedAt; self.expiresAt = expiresAt; self.recordRevision = recordRevision
    }
}
