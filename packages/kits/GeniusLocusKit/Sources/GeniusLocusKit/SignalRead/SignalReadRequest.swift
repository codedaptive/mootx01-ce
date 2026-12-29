import Foundation
import LocusKit

public struct SignalReadRequest: Sendable {
    public let query: String
    public let signal: SignalSelector
    public let mode: String
    public let filter: LocusKit.Filter
    public let limit: Int
    public let budget: Int?

    public init(query: String, signal: SignalSelector, mode: String,
                filter: LocusKit.Filter = .all([]), limit: Int = 10, budget: Int? = nil) {
        self.query = query
        self.signal = signal
        self.mode = mode
        self.filter = filter
        self.limit = limit
        self.budget = budget
    }
}
