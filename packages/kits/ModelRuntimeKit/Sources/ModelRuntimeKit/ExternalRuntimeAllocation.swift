import Foundation

public struct ExternalRuntimeAllocation: Sendable, Equatable {
    public let id: String; public let ownerID: String; public let estimatedPeakBytes: Int64
    public let observedResidentBytes: Int64?; public let observedWorkerBytes: Int64?
    public let sampledAt: Date?; public let workerIncluded: Bool
    /// Stores the allocation's fields as given; no value is checked here.
    /// `registerExternalAllocation(_:)` and `updateExternalAllocation(_:)` validate them.
    /// Omitted observations are nil, and `workerIncluded` defaults to false. When
    /// `workerIncluded` is true, `observedWorkerBytes` is not added to the charge.
    public init(id: String, ownerID: String, estimatedPeakBytes: Int64,
                observedResidentBytes: Int64? = nil, observedWorkerBytes: Int64? = nil,
                sampledAt: Date? = nil, workerIncluded: Bool = false) {
        self.id = id; self.ownerID = ownerID; self.estimatedPeakBytes = estimatedPeakBytes
        self.observedResidentBytes = observedResidentBytes; self.observedWorkerBytes = observedWorkerBytes
        self.sampledAt = sampledAt; self.workerIncluded = workerIncluded
    }
}
