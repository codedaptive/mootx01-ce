import Foundation

public struct FeaturePreference: Codable, Sendable, Equatable {
    enum CodingKeys: String, CodingKey {
        case taskID = "taskId"
        case enabled
        case desiredQualityProfile
        case upgradePolicy
    }

    public let taskID: String
    public let enabled: Bool
    public let desiredQualityProfile: String?
    public let upgradePolicy: ProviderUpgradePolicy
    public init(taskID: String, enabled: Bool = true, desiredQualityProfile: String? = nil,
                upgradePolicy: ProviderUpgradePolicy = .init()) {
        self.taskID = taskID; self.enabled = enabled; self.desiredQualityProfile = desiredQualityProfile
        self.upgradePolicy = upgradePolicy
    }
    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        taskID = try values.decode(String.self, forKey: .taskID)
        enabled = try values.decode(Bool.self, forKey: .enabled)
        desiredQualityProfile = try values.decodeIfPresent(String.self, forKey: .desiredQualityProfile)
        upgradePolicy = try values.decodeIfPresent(ProviderUpgradePolicy.self, forKey: .upgradePolicy) ?? .init()
    }
}
