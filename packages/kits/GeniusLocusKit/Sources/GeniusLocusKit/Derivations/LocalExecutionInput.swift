import Foundation

public struct LocalExecutionInput: Codable, Sendable, Equatable {
    public let resourceClass: WorkerResourceClass
    public let thermal: LocalThermalState
    public let power: LocalPowerState
    public let lifecycle: LocalLifecycleState
    public let lowPowerMode: Bool
    public init(resourceClass: WorkerResourceClass, thermal: LocalThermalState, power: LocalPowerState,
                lifecycle: LocalLifecycleState, lowPowerMode: Bool) {
        self.resourceClass = resourceClass; self.thermal = thermal; self.power = power
        self.lifecycle = lifecycle; self.lowPowerMode = lowPowerMode
    }
}
