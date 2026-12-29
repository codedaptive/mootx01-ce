import Foundation

public enum KGFactModality: String, Codable, Sendable {
    case factual
    case quoted
    case hypothetical
    case uncertain
}
