import Foundation

/// What a mootai child reported about itself (`MootAIChild.health`).
public struct MootAIHealth: Sendable, Equatable {
    /// Free slots per chip.
    public let slots: ChipSlotCount?
    /// Every model's load state.
    public let loadStates: [ModelLoadStatus]
    /// The child's resident memory; nil when the kernel does not report it.
    public let residentBytes: Int64?
}
