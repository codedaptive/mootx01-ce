import Foundation

public enum ShapedFactOutcome: String, Codable, Sendable {
    case completeWithResults
    case completeEmpty
    case partial
    case rejected
    case unsupported
}
