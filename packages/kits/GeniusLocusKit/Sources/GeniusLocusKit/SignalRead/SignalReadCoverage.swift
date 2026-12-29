import Foundation
import LocusKit

/// Unknown counts remain absent; an unmeasured generation is never complete.
public struct SignalReadCoverage: Codable, Sendable, Equatable {
    public let eligible: Int?
    public let indexed: Int?
    public let returned: Int
    public let complete: Bool?

    public init(eligible: Int? = nil, indexed: Int? = nil, returned: Int = 0,
                complete: Bool? = nil) {
        self.eligible = eligible
        self.indexed = indexed
        self.returned = returned
        self.complete = complete
    }
}
