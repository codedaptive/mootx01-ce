import Foundation
import LocusKit

public enum SignalReadError: Error, Sendable, Equatable {
    case invalidMode(String)
    case invalidLimit(Int)
    case invalidBudget(Int)
    case emptyQuery
    case unsupportedFilter
}
