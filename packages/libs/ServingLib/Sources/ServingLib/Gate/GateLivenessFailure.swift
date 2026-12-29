public struct GateLivenessFailure: Error, Sendable, Equatable {
    public let bound: Duration
    public let stalledFor: Duration
    public let maxConcurrent: Int
    public let maxQueued: Int

    public init(bound: Duration, stalledFor: Duration, maxConcurrent: Int, maxQueued: Int) {
        self.bound = bound
        self.stalledFor = stalledFor
        self.maxConcurrent = maxConcurrent
        self.maxQueued = maxQueued
    }
}
