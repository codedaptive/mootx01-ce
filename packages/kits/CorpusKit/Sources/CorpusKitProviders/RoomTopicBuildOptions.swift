import Foundation

public struct RoomTopicBuildOptions: Sendable {
    public var rank: Int
    public var maxIterations: Int
    public var seed: UInt64
    public var maxDocuments: Int
    public var maxCells: Int
    public var minimumSources: Int
    public init(rank: Int = 32, maxIterations: Int = 100, seed: UInt64 = 0xDEADBEEFCAFEBABE,
                maxDocuments: Int = 10_000_000, maxCells: Int = 2_000_000, minimumSources: Int = 3) {
        self.rank = rank; self.maxIterations = maxIterations; self.seed = seed
        self.maxDocuments = maxDocuments; self.maxCells = maxCells; self.minimumSources = minimumSources
    }
}
