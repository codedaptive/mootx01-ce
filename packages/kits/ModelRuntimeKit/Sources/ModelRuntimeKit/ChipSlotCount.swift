import Foundation

/// Free slots per chip, each 0 through `ChipLanes.slotsPerChip`.
public struct ChipSlotCount: Sendable, Equatable, Codable {
    /// Free Neural Engine slots.
    public let neuralEngine: Int
    /// Free GPU slots.
    public let gpu: Int
    /// Free CPU slots.
    public let cpu: Int

    /// Free slots on each chip.
    public init(neuralEngine: Int, gpu: Int, cpu: Int) {
        self.neuralEngine = neuralEngine
        self.gpu = gpu
        self.cpu = cpu
    }
}
