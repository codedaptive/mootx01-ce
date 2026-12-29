import Foundation

public enum CanonicalFactModality: String, Codable, Sendable {
    case factual
    case quoted
    case hypothetical
    case uncertain
}
