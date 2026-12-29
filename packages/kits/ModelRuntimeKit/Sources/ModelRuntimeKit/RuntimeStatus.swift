import Foundation

public struct RuntimeStatus: Sendable, Equatable {
    public let loadedPackages: [String]; public let physicalCopies: Int; public let reservedBytes: Int64
    public let observedResidentBytes: Int64?; public let observedWorkerBytes: Int64?
    /// Count of loaded backends with no observation: busy backends are skipped, and
    /// samplers returning neither resident nor worker bytes are unobserved.
    public let unobservedBackends: Int
    public let queuedRequests: Int; public let activeRequests: Int
    public let externalEstimatedBytes: Int64
    public let externalObservedResidentBytes: Int64?
    public let externalObservedWorkerBytes: Int64?
    public let externalSamplesAt: Date?
}
