import Foundation

public struct RoomTopicBuildReport: Sendable {
    public let requested: Int
    public let covered: Int
    public let oldGeneration: String?
    public let newGeneration: String?
    public let completed: Bool
    public let reason: String?
    public let rank: Int
    public let iterations: Int
    /// Kernel RMS: sqrt(sum squared reconstruction error / (sources × vocabulary)).
    public let reconstructionError: Float
}
