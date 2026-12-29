import Foundation

public struct PreferredWorkerDecision: Codable, Sendable {
    enum CodingKeys: String, CodingKey {
        case execution, selectedDeviceID = "selectedDeviceId", registrationID = "registrationId", reason, reconsiderAt
    }
    public let execution: WorkerExecution
    public let selectedDeviceID: String?
    public let registrationID: String?
    public let reason: String
    public let reconsiderAt: Int64?
    public var owed: Bool { execution != .disabled }
}
