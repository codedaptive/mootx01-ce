import Foundation

public struct ProviderUpgradeTicket: Codable, Sendable, Equatable {
    public let id: String
    public let workKey: WorkKey
    public let previousResultID: String
    public let targetProfile: QualifiedWorkerProfile
    public let firstOwedAt: Int64
    public var state: ProviderUpgradeState
    enum CodingKeys: String, CodingKey { case id, workKey, previousResultID = "previousResultId", targetProfile, firstOwedAt, state }
    public init(workKey: WorkKey, previousResultID: String, targetProfile: QualifiedWorkerProfile, firstOwedAt: Int64) throws {
        // Target identity, not catalog rank or receipt time: rank edits never replay a terminal attempt.
        let identity = [try workKey.digest(), targetProfile.packageID, targetProfile.providerRecipeID,
            targetProfile.qualityProfileID, String(targetProfile.contractVersion), targetProfile.language]
        id = DerivationIdentity.digest(namespace: "moot.provider-upgrade.v1", canonicalData: try DerivationIdentity.canonicalData(identity))
        self.workKey = workKey; self.previousResultID = previousResultID; self.targetProfile = targetProfile
        self.firstOwedAt = firstOwedAt; state = .pending
    }
}
