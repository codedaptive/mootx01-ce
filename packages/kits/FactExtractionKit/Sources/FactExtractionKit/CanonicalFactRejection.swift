import Foundation

public enum CanonicalFactRejection: String, Codable, Sendable, Equatable {
    case emptyValue
    case unsupportedPredicate
    case invalidCalendarValue
}
