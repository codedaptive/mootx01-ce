import Foundation

public struct DeviceExecutionPreference: Codable, Sendable, Equatable {
    enum CodingKeys: String, CodingKey {
        case deviceID = "deviceId"
        case taskID = "taskId"
        case mode
        case localBudget
        case remoteWaitMillis
        case fallback
    }

    public let deviceID: String
    public let taskID: String
    public let mode: DeviceExecutionMode
    public let localBudget: WorkerResourceClass
    public let remoteWaitMillis: Int64
    public let fallback: WorkerFallback
    public init(deviceID: String, taskID: String, mode: DeviceExecutionMode = .auto,
                localBudget: WorkerResourceClass = .desktop,
                remoteWaitMillis: Int64 = 86_400_000, fallback: WorkerFallback = .localAfterWait) {
        self.deviceID = deviceID; self.taskID = taskID; self.mode = mode
        self.localBudget = localBudget; self.remoteWaitMillis = max(0, remoteWaitMillis)
        self.fallback = fallback
    }
}
