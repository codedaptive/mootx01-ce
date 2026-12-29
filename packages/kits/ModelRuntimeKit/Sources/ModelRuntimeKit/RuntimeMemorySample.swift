import Foundation

public struct RuntimeMemorySample: Sendable {
    public let residentBytes: Int64?; public let workerBytes: Int64?; public let sampledAt: Date
    /// Stores the sample as given. A nil byte count means the backend did not measure that
    /// value, and `status(now:)` leaves it out of its sums.
    public init(residentBytes: Int64?, workerBytes: Int64?, sampledAt: Date) {
        self.residentBytes = residentBytes; self.workerBytes = workerBytes; self.sampledAt = sampledAt
    }
}
