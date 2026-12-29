import Foundation

public struct ScopedBuildReport: Sendable, Equatable {
    public let requested: Int
    public let covered: Int
    public let oldGeneration: String?
    public let newGeneration: String?
    public let completed: Bool
    public let reason: String?
}
